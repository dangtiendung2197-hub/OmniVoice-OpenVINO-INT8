use anyhow::{bail, ensure, Result};
use clap::Parser;
use std::{
    ffi::{c_char, c_void, CStr, CString},
    fs,
    io::{Read, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::Mutex,
    time::Instant,
};
#[derive(Parser)]
struct Args {
    #[arg(long)]
    model: String,
    #[arg(long)]
    codec: String,
    #[arg(long)]
    text: Option<String>,
    #[arg(long, conflicts_with = "text", required_unless_present = "text")]
    lines: Option<PathBuf>,
    #[arg(long, default_value = "vi")]
    language: String,
    #[arg(long,default_value_t=4,value_parser=clap::value_parser!(u32).range(1..=32))]
    threads: u32,
    #[arg(long,default_value_t=8,value_parser=clap::value_parser!(i32).range(1..=64))]
    steps: i32,
    #[arg(long, default_value_t = 42)]
    seed: u64,
    #[arg(long, requires = "ref_text")]
    ref_audio: Option<PathBuf>,
    #[arg(long, requires = "ref_audio")]
    ref_text: Option<String>,
    #[arg(long, conflicts_with = "capture")]
    ir: Option<PathBuf>,
    #[arg(long)]
    capture: Option<PathBuf>,
    #[arg(short, long)]
    output: PathBuf,
}
#[repr(C)]
struct Audio {
    samples: *mut f32,
    n: i32,
    rate: i32,
    channels: i32,
}
extern "C" {
    fn load_model(m: *const c_char, c: *const c_char) -> *mut c_void;
    fn speak(
        ctx: *mut c_void,
        text: *const c_char,
        lang: *const c_char,
        steps: i32,
        seed: u64,
        r: *const f32,
        n: i32,
        transcript: *const c_char,
        out: *mut Audio,
    ) -> i32;
    fn ov_free(c: *mut c_void);
    fn ov_audio_free(a: *mut Audio);
    fn ov_last_error() -> *const c_char;
}
struct Context(*mut c_void);
impl Drop for Context {
    fn drop(&mut self) {
        unsafe { ov_free(self.0) }
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        unsafe { ov_audio_free(self) }
    }
}
enum Hook {
    Capture(fs::File),
    Worker(Child),
}
static HOOK: Mutex<Option<Hook>> = Mutex::new(None);
impl Drop for Hook {
    fn drop(&mut self) {
        if let Self::Worker(p) = self {
            drop(p.stdin.take());
            let _ = p.wait();
        }
    }
}
// Called synchronously by the patched MaskGIT loop. All lengths are checked in C++.
#[no_mangle]
unsafe extern "C" fn rust_step(
    s: i32,
    t: i32,
    ids: *const i32,
    a: *const i32,
    att: *const i32,
    out: *mut f32,
) -> i32 {
    let result = (|| -> Result<i32> {
        ensure!(t > 0 && t <= s && s <= 4096, "Invalid sequence length");
        let n = s as usize;
        let mut guard = HOOK.lock().unwrap();
        let hook = guard.as_mut().unwrap();
        let w: &mut dyn Write = match hook {
            Hook::Capture(f) => f,
            Hook::Worker(p) => p.stdin.as_mut().unwrap(),
        };
        w.write_all(&s.to_le_bytes())?;
        w.write_all(&t.to_le_bytes())?;
        for (ptr, len) in [(ids, 16 * n), (a, 2 * n), (att, 2 * n * n)] {
            w.write_all(std::slice::from_raw_parts(ptr.cast(), 4 * len))?;
        }
        w.flush()?;
        if let Hook::Worker(p) = hook {
            p.stdout
                .as_mut()
                .unwrap()
                .read_exact(std::slice::from_raw_parts_mut(
                    out.cast(),
                    4 * 2 * t as usize * 8200,
                ))?;
            return Ok(1);
        }
        Ok(0)
    })();
    result.unwrap_or_else(|e| {
        eprintln!("Step failed: {e}");
        -1
    })
}
fn run(a: Args) -> Result<()> {
    ensure!(!a.output.exists(), "Output exists");
    std::env::set_var("OMNI_THREADS", a.threads.to_string());
    std::env::remove_var("OMNI_HOOK");
    let mut samples = Vec::new();
    if let Some(p) = a.ref_audio {
        let mut wav = hound::WavReader::open(p)?;
        let spec = wav.spec();
        ensure!(
            spec.channels == 1
                && spec.sample_rate == 24000
                && spec.bits_per_sample == 16
                && wav.len() > 0
                && wav.len() <= 360000,
            "Expected 24 kHz mono PCM16 WAV, max 15 s"
        );
        for v in wav.samples::<i16>() {
            samples.push(v? as f32 / 32768.)
        }
    }
    let m = CString::new(a.model)?;
    let c = CString::new(a.codec)?;
    let batch = a.lines.is_some();
    let input = if let Some(path) = a.lines {
        fs::read_to_string(path)?
    } else {
        a.text.unwrap()
    };
    ensure!(!input.trim().is_empty(), "Empty input");
    if batch {
        fs::create_dir_all(&a.output)?;
    }
    let texts = if batch {
        input
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
    } else {
        vec![input.as_str()]
    };
    std::env::remove_var("OMNI_IR_ONLY");
    let lang = CString::new(a.language)?;
    let transcript = CString::new(a.ref_text.unwrap_or_default())?;
    let start = Instant::now();
    let hook = if let Some(ir) = a.ir {
        std::env::set_var("OMNI_IR_ONLY", "1");
        let worker = std::env::current_exe()?.with_file_name("ov-step");
        let mut child = Command::new(worker)
            .arg(ir)
            .arg(a.threads.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut ready = [0u8];
        child.stdout.as_mut().unwrap().read_exact(&mut ready)?;
        ensure!(ready == [1], "Worker startup failed");
        Some(Hook::Worker(child))
    } else if let Some(path) = a.capture {
        Some(Hook::Capture(fs::File::create_new(path)?))
    } else {
        None
    };
    if hook.is_some() {
        std::env::set_var("OMNI_HOOK", "1");
        *HOOK.lock().unwrap() = hook;
    }
    let ctx = Context(unsafe { load_model(m.as_ptr(), c.as_ptr()) });
    ensure!(!ctx.0.is_null(), "Model load failed");
    eprintln!("Setup {:.3}s", start.elapsed().as_secs_f64());
    for (index, txt) in texts.into_iter().enumerate() {
        let text = CString::new(txt)?;
        let output = if batch {
            a.output.join(format!("{:04}.wav", index + 1))
        } else {
            a.output.clone()
        };
        let mut audio = Audio {
            samples: std::ptr::null_mut(),
            n: 0,
            channels: 0,
            rate: 0,
        };

        let clock = Instant::now();
        let status = unsafe {
            speak(
                ctx.0,
                text.as_ptr(),
                lang.as_ptr(),
                a.steps,
                a.seed,
                samples.as_ptr(),
                samples.len() as i32,
                transcript.as_ptr(),
                &mut audio,
            )
        };
        let elapsed = clock.elapsed().as_secs_f64();
        if status != 0 {
            let err = unsafe { ov_last_error() };
            if !err.is_null() {
                bail!("{:?}", unsafe { CStr::from_ptr(err) })
            }
            bail!("synthesis failed: {status}")
        }
        ensure!(
            audio.n > 0 && audio.channels == 1 && audio.rate == 24000 && !audio.samples.is_null(),
            "Invalid audio"
        );
        let pcm = unsafe { std::slice::from_raw_parts(audio.samples, audio.n as usize) };
        ensure!(pcm.iter().all(|x| x.is_finite()), "Invalid samples");
        let mut file = hound::WavWriter::new(
            std::io::BufWriter::new(fs::File::create_new(output)?),
            hound::WavSpec {
                channels: 1,
                sample_rate: 24000,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            },
        )?;
        for &v in pcm {
            file.write_sample((v.clamp(-1., 1.) * 32767.).round() as i16)?;
        }
        file.finalize()?;
        let duration = audio.n as f64 / 24000.;
        eprintln!(
            "Audio {duration:.3}s in {elapsed:.3}s RTF {:.3}",
            elapsed / duration
        );
    }
    Ok(())
}
#[no_mangle]
pub extern "C" fn rust_main(argc: i32, argv: *const *const c_char) -> i32 {
    let a = Args::parse_from((0..argc as usize).map(|i| {
        unsafe { CStr::from_ptr(*argv.add(i)) }
            .to_string_lossy()
            .into_owned()
    }));
    let r = run(a);
    drop(HOOK.lock().unwrap().take());
    match r {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{e:#}");
            1
        }
    }
}

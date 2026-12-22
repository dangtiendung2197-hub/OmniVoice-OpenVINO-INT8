#include "omnivoice.h"
extern "C" int rust_main(int,char**);
int main(int argc,char** argv){ return rust_main(argc,argv); }
extern "C" ov_context* load_model(const char* model,const char* codec) {
 ov_init_params p; ov_init_default_params(&p);
 p.model_path=model; p.codec_path=codec;
 return ov_init(&p);
}
extern "C" int speak(ov_context* ctx,const char* text,const char* lang,int steps,uint64_t seed,
 const float* ref,int len,const char* transcript,ov_audio* out){
 ov_tts_params p; ov_tts_default_params(&p);
 p.text=text; p.lang=lang; p.mg_num_step=steps; p.mg_seed=seed;
 p.chunk_duration_sec=8; p.chunk_threshold_sec=12;
 if(len){p.ref_audio_24k=ref;p.ref_n_samples=len;p.ref_text=transcript;}
 return ov_synthesize(ctx,&p,out);
}


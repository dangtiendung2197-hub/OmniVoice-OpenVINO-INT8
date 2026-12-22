import pathlib,sys
src=pathlib.Path(sys.argv[1])/'src'
def patch(file,old,new):
 p=src/file
 s=p.read_text(encoding="utf8")
 if new in s:return
 assert s.count(old)==1,old
 p.write_text(s.replace(old,new),encoding="utf8")
patch("backend.h","int n = (int) std::thread::hardware_concurrency() / 2;",'int n = std::getenv("OMNI_THREADS") ? std::atoi(std::getenv("OMNI_THREADS")) : 4;')
patch("maskgit-tts.h","struct MaskgitConfig {",'''extern "C" int rust_step(int s,int t,const int32_t* ids,const int32_t* audio,const int32_t* att,float* out);
struct MaskgitConfig {''')
patch("maskgit-tts.h","std::vector<float>                          logits_full =",'''std::vector<float> logits_full;
        if (std::getenv("OMNI_HOOK")) {
            if(K!=8 || V!=1025 || B_prime!=2 || hidden_dump) {
                pipeline_tts_llm_batched_ctx_free(pt,&batched_ctx);
                return {};
            }
            logits_full.resize(2ull*T*K*V);
            int status=rust_step(S,T,prompt->input_ids.data(),prompt->audio_mask.data(),prompt->attention_mask.data(),logits_full.data());
            if(status<0) {pipeline_tts_llm_batched_ctx_free(pt,&batched_ctx);return {};}
            if(status==0) logits_full.clear();
        }
        if(logits_full.empty()) logits_full =''')
patch("pipeline-tts.cpp","if (!wctx_alloc(&pt->wctx, bp.backend)) {",'if (!std::getenv("OMNI_IR_ONLY") && !wctx_alloc(&pt->wctx, bp.backend)) {')

#include <openvino/c/openvino.h>
#include <stdio.h>
#include <stdint.h>
#define CHECK(call) do{if((call)!=OK){fprintf(stderr,"%s: %s\n",#call,ov_get_last_err_msg());return 1;}}while(0)
int main(int argc,char **argv){
 if(argc!=3)return 2;
 ov_core_t *core=NULL; ov_compiled_model_t *model=NULL; ov_infer_request_t *req=NULL;
 CHECK(ov_core_create(&core));
 CHECK(ov_core_compile_model_from_file(core,argv[1],"CPU",6,&model,"INFERENCE_NUM_THREADS",argv[2],"NUM_STREAMS","1","INFERENCE_PRECISION_HINT","f32"));
 CHECK(ov_compiled_model_create_infer_request(model,&req));
 putchar(1);fflush(stdout);
 int32_t s,t;
 while(fread(&s,4,1,stdin)==1){
   if(fread(&t,4,1,stdin)!=1 || s<1 || s>4096 || t<1 || t>s)return 3;
   int64_t dims[3][3]={{2,8,s},{2,s,1},{2,s,s}};
   ov_tensor_t *in[3]={0},*out=NULL;
   void *ptr;size_t count;
   for(size_t j=0;j<3;j++){
     ov_shape_t shape={j==1?2:3,dims[j]};
     CHECK(ov_tensor_create(I32,shape,&in[j]));
     CHECK(ov_tensor_data(in[j],&ptr));CHECK(ov_tensor_get_size(in[j],&count));
     if(fread(ptr,4,count,stdin)!=count)return 4;
     CHECK(ov_infer_request_set_input_tensor_by_index(req,j,in[j]));
   }
   CHECK(ov_infer_request_infer(req));
   CHECK(ov_infer_request_get_output_tensor_by_index(req,0,&out));
   ov_element_type_e type;
   CHECK(ov_tensor_get_size(out,&count));CHECK(ov_tensor_get_element_type(out,&type));
   if(count!=2ull*s*8200 || type!=F32)return 5;
   CHECK(ov_tensor_data(out,&ptr));
   // Conditional audio at end of first row, unconditional at start of second.
   for(int b=0;b<2;b++){
      size_t n=(size_t)t*8200;
      if(fwrite((float*)ptr+(b?s:s-t)*8200,4,n,stdout)!=n)return 6;
   }
   fflush(stdout);
   ov_tensor_free(out);
   for(int j=0;j<3;j++)ov_tensor_free(in[j]);
 }
 ov_infer_request_free(req);ov_compiled_model_free(model);ov_core_free(core);
 return 0;
}

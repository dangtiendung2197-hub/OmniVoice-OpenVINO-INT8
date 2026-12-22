"""Export the k2-fsa 0.6B checkpoint to an OpenVINO diffusion step."""
import sys, numpy as np, openvino as ov, openvino.opset13 as op
from safetensors import safe_open
f=safe_open(sys.argv[1],framework="numpy")
def w(name):
    return op.constant(f.get_tensor(name+'.weight'))
def i(n):
    return op.constant(np.array(n,np.int32))
def z(x):
    return op.constant(np.float32(x))
def shape(x,d):
    return op.reshape(x,i(d),False)
def expand(x,n):
    return op.unsqueeze(x,i([n]))
def linear(x,key):
    return op.matmul(x,w(key),False,True,name=key)
def norm(x,k):
    return x/op.sqrt(op.reduce_mean(x*x,i([-1]),True)+z(1e-6))*w(k)
ids=op.parameter([2,8,-1],np.int32,name='ids')
audio=op.parameter([2,-1],np.int32,name='audio')
att=op.parameter([2,-1,-1],np.int32,name='att')
pos=op.range(i(0),op.gather(op.shape_of(ids,'i32'),i(2),i(0)),i(1),'i32')
angle=expand(op.convert(pos,'f32'),1)*op.constant((1e6**(-np.arange(64)/64)).astype(np.float32))
cs,sn=op.cos(angle),op.sin(angle)
def rope(x):
    split=op.split(x,i(-1),2)
    a,b=split.output(0),split.output(1)
    return op.concat([op.subtract(op.multiply(a,cs),op.multiply(b,sn)),op.add(op.multiply(b,cs),op.multiply(a,sn))],-1)
text=op.gather(w('llm.embed_tokens'),op.gather(ids,i(0),i(1)),i(0))
offset=i(np.arange(8).reshape(1,8,1)*1025)
emb=op.gather(w('audio_embeddings'),ids*expand(audio,1)+offset,i(0))
x=op.select(op.equal(expand(audio,2),i(1)),op.reduce_sum(emb,i([1]),False),text)
mask=op.select(op.equal(expand(att,1),i(1)),z(0),z(-1e9))
def project(x,key,n):
    return op.transpose(shape(linear(x,key),[2,-1,n,128]),i([0,2,1,3]))
def repeat(x):
    return shape(op.tile(expand(x,2),i([1,1,2,1,1])),[2,16,-1,128])
for j in range(28):
    p=f'llm.layers.{j}.'
    y=norm(x,p+'input_layernorm')
    a=p+'self_attn.'
    q=rope(norm(project(y,a+'q_proj',16),a+'q_norm'))
    k=rope(norm(project(y,a+'k_proj',8),a+'k_norm'))
    v=project(y,a+'v_proj',8)
    h=op.scaled_dot_product_attention(q,repeat(k),repeat(v),mask)
    x=x+linear(shape(op.transpose(h,i([0,2,1,3])),[2,-1,2048]),a+'o_proj')
    y=norm(x,p+'post_attention_layernorm')
    m=p+'mlp.'
    x=x+linear(op.swish(linear(y,m+'gate_proj'))*linear(y,m+'up_proj'),m+'down_proj')
out=linear(norm(x,'llm.norm'),'audio_heads')
model=ov.Model([out],[ids,audio,att])
ov.save_model(model,sys.argv[2],compress_to_fp16=False)

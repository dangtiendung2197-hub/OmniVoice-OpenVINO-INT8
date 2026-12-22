import sys, numpy as np, openvino as ov, nncf
def batches(path):
    with open(path,'rb') as f:
        while True:
            head=np.fromfile(f,'<i4',2)
            if not head.size: return
            s,t=map(int,head)
            assert 0<t<=s<=4096
            yield [np.fromfile(f,'<i4',int(np.prod(d))).reshape(d) for d in ((2,8,s),(2,s),(2,s,s))]
data=[row for path in sys.argv[3:] for row in batches(path)]
model=ov.Core().read_model(sys.argv[1])
print('Calibration samples',len(data),flush=True)
q=nncf.quantize(model,nncf.Dataset(data),subset_size=len(data),
    model_type=nncf.ModelType.TRANSFORMER,preset=nncf.QuantizationPreset.MIXED,
    ignored_scope=nncf.IgnoredScope(types=['Gather'],names=['audio_heads']))
ov.save_model(q,sys.argv[2],compress_to_fp16=False)

#!/bin/sh
# Rebuild on Linux x86-64 glibc with Rust stable, CMake, Python 3, tar and C++17.
set -eu
cd "$(dirname "$0")"
mkdir -p cpp/ggml vendor include
tar -xzf omnivoice.cpp.tar.gz -C cpp
tar -xzf ggml.tar.gz -C cpp/ggml
tar -xzf vendor.tar.gz -C vendor
tar -xzf ov-headers.tar.gz -C include
python3 patch.py cpp
cmake -S cpp -B build -DCMAKE_BUILD_TYPE=Release -DGGML_CCACHE=OFF -DBUILD_SHARED_LIBS=OFF -DGGML_NATIVE=OFF -DGGML_OPENMP=OFF -DGGML_AVX_VNNI=OFF -DGGML_BMI2=ON -DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_F16C=ON
cmake --build build -j2 --target omnivoice-core
RUSTFLAGS="-C target-cpu=x86-64-v3" cargo --config 'source.crates-io.replace-with="local"' --config 'source.local.directory="vendor"' build --offline --release --locked -j2
g++ -O3 -std=c++17 -DOMNIVOICE_STATIC -Icpp/src bridge.cpp -Wl,--start-group target/release/libomni_hybrid.a build/libomnivoice-core.a build/ggml/src/*.a -Wl,--end-group -lpthread -lm -ldl -o omni-hybrid
cc -O2 -Iinclude step.c ../libs/libopenvino_c.so.2651 -Wl,-rpath,'$ORIGIN/libs' -o ov-step.bin

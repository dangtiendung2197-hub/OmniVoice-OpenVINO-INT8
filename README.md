# Higgs Audio 2 · OmniVoice OpenVINO INT8 cho Linux CPU

**For research and non-commercial use only.** Bộ trọng số dành cho thử nghiệm và sử dụng phi thương mại. Mỗi thành phần có giấy phép riêng.

**Built with Meta Llama 3**

> Built with Higgs Materials licensed from Boson AI USA, Inc., Copyright Boson AI USA, Inc., All Rights Reserved and Meta Llama 3 licensed under the Meta Llama 3 Community License, Copyright Meta Platforms, Inc., All Right Reserved". based on Meta Llama 3

[Ghi công](NOTICE) · [Điều kiện sử dụng mô hình](MODEL_LICENSE.md) · [Thư viện đi kèm](licenses/THIRD-PARTY-NOTICES.txt)

[Nghe thử tiếng Việt](examples/test-int8.wav)

## Cập nhật giấy phép cho bản 1.0.0

Hai phần của bộ cài v1.0.0 đã phát hành chưa chứa đủ thông báo ghi công. Nếu đã tải bản này, **hãy bổ sung tài liệu trước khi chia sẻ lại**. Đặt hai phần, tệp SHA256SUMS và thư mục mã nguồn nhánh main cạnh nhau. Thay đường dẫn REPO dưới đây nếu tên thư mục khác.

```sh
REPO=./OmniVoice-OpenVINO-INT8
cat omnivoice-openvino-int8-linux.tar.001 omnivoice-openvino-int8-linux.tar.002 > omnivoice-openvino-int8-linux.tar
sha256sum -c "$REPO/SHA256SUMS"
tar xf omnivoice-openvino-int8-linux.tar
sh "$REPO/update-notices.sh" "OpenVINO INT8"
```

## Chạy trên Linux

Bản thử nghiệm x86-64-v3, 4 luồng, không GPU. Dùng Linux glibc với libstdc++ mới cho OpenVINO (đã thử loader và thư viện hệ thống Ubuntu 24.04 trên WSL Alpine). GGML có bản thực thi tĩnh. Không cần Python khi chạy. Giải nén vào ổ đĩa Linux cục bộ.

```sh
cd "OpenVINO INT8"
sha256sum -c SHA256SUMS
./run.sh --text "Xin chào, đây là giọng nói tiếng Việt." -o hello.wav
./bench.sh
```

Mặc định INT8, 8 bước, seed 42. Mỗi lần gọi cần đường dẫn đầu ra mới. File WAV 24 kHz mono PCM16. Để nạp mô hình một lần cho nhiều câu, dùng văn bản UTF-8, một câu ngắn mỗi dòng. Với 7,8 GB RAM, nên dùng một tiến trình điều phối, 3 hoặc 4 luồng, tránh chạy nhiều bản song song.

```sh
./run.sh --lines vanban.txt --steps 16 --threads 4 -o ketqua
./run.sh --ref-audio mau.wav --ref-text "Lời đọc khớp với mẫu." --text "Đây là câu mới." -o clone.wav
BACKEND=ggml ./run.sh --text "Đây là chế độ GGML." -o ggml.wav
```

Chỉ dùng bản ghi được phép sử dụng. WAV mẫu cần đúng định dạng trên, tối đa 15 giây. Mỗi dòng xử lý lại tham chiếu. Chưa có cache tham chiếu hay dịch vụ chạy nền giữa các lần gọi. Nếu OpenVINO thiếu thư viện hệ thống, thử GGML. Kiểm tra cờ CPU của máy ảo trong flags.txt do bench.sh xuất. Không mặc định máy ảo có AVX-512 hoặc VNNI.

## Số đo tại máy phát triển

Intel i5-12400F có AVX-VNNI, WSL2, cgroup giới hạn 4 CPU logic 0,2,4,6, 6,5 GB và swap 0. Cùng câu ví dụ đầu, 8 bước, 3 lượt liên tiếp trong một lần nạp mỗi backend. Thời gian sinh gồm xử lý văn bản, sinh mã, giải mã và hậu xử lý. Tách riêng nạp model và ghi WAV. RTF = thời gian sinh / thời lượng âm thanh. Kết quả không dự báo chính xác cho EPYC 9D25.

| Backend | Nạp (s) | Ba lượt sinh (s) | Trung vị (s) | Âm thanh (s) | RTF trung vị |
|---|---:|---|---:|---:|---:|
| GGML Q8_0 | 1,694 | 6,932 / 6,621 / 6,647 | 6,647 | 2,34 | 2,840 |
| OpenVINO FP32 | 2,688 | 4,505 / 4,287 / 4,387 | 4,387 | 2,37 | 1,851 |
| OpenVINO INT8 | 4,034 | 2,083 / 1,884 / 1,771 | 1,884 | 2,30 | 0,819 |

Thử thêm một câu khác với giọng mẫu tổng hợp dài 2,39 giây, INT8 sinh 2,58 giây trong 4,351 giây. Tổng RSS hai tiến trình lấy mẫu mỗi khoảng 0,1 giây tối đa 2,32 GiB, có thể tính trùng trang chia sẻ. Đã nghe mẫu ngắn. Chưa đánh giá WER hay độ giống giọng trên tập kiểm thử rộng. Hiệu chuẩn 16 đầu vào lấy từ 2 câu tiếng Việt chạy GGML Q8, ít hơn 160 mẫu của nhánh tham khảo. Không dùng để kết luận chất lượng tương đương FP32.

## Cấu trúc và nguồn

Rust điều phối qua FFI tĩnh đến [omnivoice.cpp](https://github.com/ServeurpersoCom/omnivoice.cpp/tree/c86095415d1b5d7983f8892799e0992a9dbce5e9) và GGML. patch.py thay cách chọn số luồng, thêm callback ở vòng MaskGIT và bỏ cấp phát trọng số LM GGML khi chọn IR. Trong chế độ IR, Rust dùng ống dẫn nhị phân tới tiến trình C OpenVINO 2026.5.1 giữ mô hình giữa các bước và câu. GGML đọc metadata và BPE từ file Q8, chạy codec FP32 và xử lý giọng mẫu. Không xoá file Q8 khi dùng INT8.

Tham khảo [issue 152](https://github.com/k2-fsa/OmniVoice/issues/152) và [nhánh OpenVINO](https://github.com/scottyeager/OmniVoice/blob/cb3cd035ed509b9ad1c1d2ef4061e412d52f72d3/docs/openvino.md). export.py dựng trực tiếp đồ thị OpenVINO từ [trọng số gốc](https://huggingface.co/k2-fsa/OmniVoice/tree/c5fdb5ccb189668d56333f77ba2629f4cd7535f4). quant.py dùng NNCF 3.5.0 SmoothQuant, giữ Gather và audio_heads ở FP32. GGUF từ [Serveurperso](https://huggingface.co/Serveurperso/OmniVoice-GGUF/tree/017094167b5c9ed565a5076ac9b3b93c5ecf5c73). Xem licenses/.

## Tái tạo trên máy phát triển

Mã nguồn nằm trong src/. Chạy sh src/build.sh để biên dịch bản glibc với Rust stable và C++17, sau đó chép omni-hybrid và ov-step.bin từ src ra thư mục gói. Bản phát hành đã liên kết chương trình chính tĩnh bằng musl, worker dùng glibc. Mã nguồn C++, thư viện Rust và header OpenVINO đã đóng gói trong src/. Cần Rust stable, Cargo, CMake, trình biên dịch C/C++17, tar và Python 3 để build lại. Khi chạy không cần Python. Nếu chép bằng thư mục qua Windows, chạy `chmod +x run.sh bench.sh omni-hybrid ov-step ov-step.bin` trước khi dùng. Dùng máy phát triển có đủ RAM, OpenVINO 2026.5.1, NNCF 3.5.0, NumPy và safetensors. IR FP32 không kèm trong gói.

```sh
python3 src/export.py /path/to/model.safetensors fp.xml
BACKEND=ggml ./run.sh --lines hieu-chuan.txt --capture vi.dat -o mau-cal
python3 src/quant.py fp.xml int8-moi.xml vi.dat
BACKEND=ggml ./run.sh --ir int8-moi.xml --text "Thử mô hình mới." -o moi.wav
```

Dữ liệu capture gồm token và mặt nạ của đầu vào. Chỉ dùng các câu và bản ghi phù hợp để lưu cục bộ. Dùng tập câu tiếng Việt đa dạng hơn khi hiệu chuẩn cho sản xuất.

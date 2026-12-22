# Điều kiện phân phối và sử dụng mô hình

**For research and non-commercial use only.** Bản này dành cho nghiên cứu và sử dụng phi thương mại. Cung cấp miễn phí vẫn có thể phục vụ mục đích thương mại. Hãy xem điều khoản gốc trước khi triển khai, đặc biệt khi có doanh thu, quảng cáo hoặc lợi ích thương mại.

## Phạm vi theo từng tệp

- `model/int8.xml` và `model/int8.bin` được chuyển từ [OmniVoice của k2-fsa](https://huggingface.co/k2-fsa/OmniVoice/tree/c5fdb5ccb189668d56333f77ba2629f4cd7535f4). Nhóm tác giả ghi CC BY-NC cho trọng số pretrained mà không nêu phiên bản ở mục License. Đồ thị được chuyển sang OpenVINO IR, hiệu chuẩn bằng dữ liệu tiếng Việt rồi lượng tử hóa một phần bằng NNCF. Giữ embedding và audio head ở FP32.
- `model/omnivoice-base-Q8_0.gguf` và `model/omnivoice-tokenizer-F32.gguf` do [Serveurperso chuyển đổi](https://huggingface.co/Serveurperso/OmniVoice-GGUF/tree/017094167b5c9ed565a5076ac9b3b93c5ecf5c73). Kho GGUF ghi [CC BY-NC 4.0](licenses/CC-BY-NC-4.0.txt). Giữ ghi công, đường dẫn giấy phép, nguồn và mô tả thay đổi khi chia sẻ.
- Codec còn đi kèm [thỏa thuận Boson Higgs Audio 2](licenses/audio-tokenizer), [Meta Llama 3 Community License](licenses/META-LLAMA-3-LICENSE.txt) và [chính sách sử dụng](licenses/META-LLAMA-3-USE-POLICY.md). Xem [tệp gốc của tokenizer](https://huggingface.co/k2-fsa/OmniVoice/blob/main/audio_tokenizer/LICENSE).

## Khi chia sẻ

Giữ README, NOTICE, tài liệu này và toàn bộ thư mục licenses trong bản phân phối. Hiển thị ghi công ở vị trí dễ thấy trong tài liệu hoặc giao diện. Điều 1.b.i của Boson và điều 1.b.i của Meta có điều kiện đặt tên khi dùng các thành phần tương ứng để tạo hoặc cải tiến mô hình hoặc phần mềm thuộc phạm vi quy định. Kiểm tra phạm vi này trước khi đặt tên cho bản phái sinh.

Điều 2 của Boson yêu cầu giấy phép mở rộng nếu vượt 100.000 người dùng hoạt động hằng năm trong năm dương lịch trước theo cách tính trong thỏa thuận, bao gồm các đơn vị liên kết. Điều 1.b.v hạn chế dùng tài liệu hoặc kết quả Higgs để cải thiện mô hình ngôn ngữ lớn khác. Chỉ dùng bản ghi giọng nói khi có quyền phù hợp.

Các điều khoản gốc được áp dụng riêng cho mỗi thành phần. Apache-2.0 của mã nguồn OmniVoice không cấp quyền thương mại cho trọng số. Tài liệu này tóm tắt các điều kiện chính và không thay thế giấy phép của chủ sở hữu.

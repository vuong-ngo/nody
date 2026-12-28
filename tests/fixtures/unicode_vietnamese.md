# Tài liệu Tiếng Việt & Unicode 🦀

Ứng dụng **nody** hỗ trợ đầy đủ dấu tiếng Việt, ký tự rộng như 日本語テスト và biểu tượng 🚀✨ ngay trên terminal mà không bị vỡ khung hay cắt giữa ký tự UTF-8.

## Danh sách kiểm thử độ rộng

- Dòng tiếng Việt có dấu rất dài cần tự động xuống dòng chính xác theo độ rộng hiển thị của cửa sổ terminal.
- 混合テキスト: tiếng Việt kết hợp 日本語 và emoji 🚀🎉 trên cùng một đoạn văn bản dài.
- [x] Đọc chuẩn UTF-8 và loại bỏ BOM
- [ ] Bảng GFM căn cột Unicode (`v0.2.0`)

> Ghi chú: ký tự CJK và emoji thường chiếm **2 cột** trên terminal, khác với độ dài byte trong bộ nhớ.

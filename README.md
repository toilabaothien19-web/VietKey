# VietKey by FadeX

**VietKey by FadeX** là bộ gõ tiếng Việt mã nguồn mở dành cho Windows, được viết hoàn toàn bằng **Rust** kết hợp **Win32 API thuần** với mục tiêu siêu nhẹ, ổn định, an toàn và hoạt động 100% ngoại tuyến.

- **Trang chủ:** [fadex.vn](https://fadex.vn)
- **Mã nguồn:** [github.com/toilabaothien19-web/VietKey](https://github.com/toilabaothien19-web/VietKey)
- **Giấy phép:** GNU GPL-3.0

---

## Điểm nổi bật

- **Siêu nhẹ & 0 thư viện ngoài:** Toàn bộ lõi xử lý và giao diện Win32 native được biên dịch không phụ thuộc crate bên thứ ba, file thực thi gọn nhẹ (~130 KB), tiêu thụ RAM tối thiểu.
- **100% Ngoại tuyến & Minh bạch:** Không chứa mã kết nối mạng, không thu thập dữ liệu bàn phím, không gửi telemetry.
- **Không yêu cầu quyền Administrator:** Chạy ở mức `asInvoker`, tự khởi động qua `HKCU`, hỗ trợ DPI Per-Monitor V2 chuẩn Windows 11.
- **Thân thiện với game & lập trình:** Tự động loại trừ các ứng dụng/game cấu hình sẵn, hỗ trợ chống dính dấu khi giữ phím di chuyển và ghi nhớ trạng thái gõ theo từng cửa sổ.

---

## Tính năng chính

### Gõ tiếng Việt & Chính tả
- **Kiểu gõ linh hoạt:** Hỗ trợ **Telex**, **VNI** và chế độ song song **Telex + VNI**.
- **Quy tắc đặt dấu:** Tùy chọn kiểu mới (`hoà`, `uý`) hoặc kiểu cũ (`hòa`, `úy`).
- **Kiểm tra chính tả & Tự khôi phục:** Tự động nhận diện và khôi phục từ tiếng Anh khi gõ sai cấu trúc âm tiết tiếng Việt.
- **Hoàn nguyên nhanh bằng `Esc`:** Nhấn `Esc` khi đang gõ dở để trả lại nguyên văn chuỗi ký tự gốc.
- **Gõ tắt phụ âm nhanh (tùy chọn):** Hỗ trợ phụ âm đầu (`f`→`ph`, `j`→`gi`, `w`→`qu`) và phụ âm cuối (`g`→`ng`, `h`→`nh`, `k`→`ch`).
- **Sửa lỗi thanh địa chỉ trình duyệt:** Khắc phục tình trạng nhân đôi hoặc ăn ký tự trên thanh địa chỉ trình duyệt và các ô nhập liệu có tự động gợi ý.

### Tự động hóa & Tiện ích nâng cao
- **Gõ tắt (Macro):** Hỗ trợ viết hoa thông minh (`ko`→`không`, `Ko`→`Không`, `KO`→`KHÔNG`), hỗ trợ nhiều dòng (`\n`) và tùy chọn bật ngay cả ở chế độ Tiếng Anh (`E`).
- **Smart Switch:** Tự động ghi nhớ và chuyển đổi trạng thái Việt (`V`) / Anh (`E`) riêng cho từng ứng dụng.
- **Danh sách loại trừ (Exclude List):** Tự động bỏ qua xử lý phím khi chuyển sang các ứng dụng/game trong danh sách (mặc định có sẵn `valorant.exe`, `cs2.exe`, `windowsterminal.exe`, dễ dàng thêm/xóa trong Cài đặt).
- **Game-Friendly Telex:** Bỏ qua phím đang bị giữ lặp liên tục (`W/A/S/D`) để không làm gián đoạn thao tác di chuyển trong game.
- **Cứu chữ quên bật dấu & Chuyển mã Clipboard:**
  - Bôi đen đoạn gõ nhầm khi quên bật tiếng Việt (ví dụ `tooi ddi hocj`) và nhấn phím tắt để chuyển lại thành `tôi đi học`.
  - Công cụ chuyển đổi nhanh qua Clipboard: `CHỮ HOA`, `chữ thường`, `Viết hoa đầu câu`, `Bỏ dấu tiếng Việt`.
- **Phát hiện xung đột:** Tự động kiểm tra và cảnh báo nếu phát hiện bộ gõ tiếng Việt khác đang chạy song song.

### Giao diện & Hiển thị
- **Biểu tượng khay hệ thống tối giản:** Chữ `V` / `E` sắc nét trên nền trong suốt, tự động đổi màu trắng/đen theo giao diện Sáng/Tối của Taskbar Windows (kèm tùy chọn luôn chữ trắng hoặc nền Đỏ-Xanh cổ điển).
- **Float Badge (tùy chọn):** Hiển thị biểu tượng `V`/`E` nhỏ nổi ở góc màn hình khi chạy ứng dụng toàn màn hình (không cướp focus).
- **Cửa sổ Cài đặt Native:** Mở nhanh bằng cách nhấp đúp vào biểu tượng khay hệ thống.

---

## Phím tắt mặc định

| Phím tắt | Chức năng |
| :--- | :--- |
| `Ctrl + Shift` hoặc `Alt + Z` | Chuyển đổi nhanh chế độ Tiếng Việt (`V`) / Tiếng Anh (`E`) |
| `Esc` | Hoàn nguyên từ đang gõ về chuỗi ký tự gốc |
| `Ctrl + Shift + F9` | Cứu đoạn văn bản đã bôi đen bị gõ nhầm lúc quên bật dấu |

---

## Cấu hình & Gõ tắt

Toàn bộ dữ liệu cấu hình được lưu cục bộ tại thư mục:
- **Cài đặt:** `%APPDATA%\VietKey-RS\config.ini`
- **Bảng gõ tắt:** `%APPDATA%\VietKey-RS\macros.txt`

Định dạng file `macros.txt` (mỗi dòng một từ tắt, dùng `#` để ghi chú, dùng `\n` để xuống dòng):

```text
# Ví dụ gõ tắt
vn=Việt Nam
ko=không
dc=được
sig=Trân trọng,\nFadeX
```

---

## Tự biên dịch từ mã nguồn

Yêu cầu **Rust** (stable toolchain) với target `x86_64-pc-windows-msvc`:

```bash
# Chạy toàn bộ unit tests
cargo test --workspace

# Kiểm tra lints
cargo clippy --workspace --all-targets -- -D warnings

# Biên dịch bản release cho Windows x64
cargo build --release -p windows-app --target x86_64-pc-windows-msvc
```

File thực thi sau khi biên dịch nằm tại `target/x86_64-pc-windows-msvc/release/windows-app.exe`.

---

## Bảo mật & Quyền riêng tư

VietKey by FadeX chạy hoàn toàn ngoại tuyến và không lưu trữ hay truyền tải bất kỳ dữ liệu bàn phím nào. Xem chi tiết tại [PRIVACY.md](PRIVACY.md) và [SECURITY_AND_SIGNING.md](SECURITY_AND_SIGNING.md).

## Code Signing Policy

Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

- **Committers and Reviewers:** Lê Huỳnh Bảo Thiện (`@toilabaothien19-web`)
- **Approvers:** Lê Huỳnh Bảo Thiện (`@toilabaothien19-web`)
- **Privacy Policy:** This program runs 100% offline and does not collect, store, or transmit any keystrokes or user data. See [PRIVACY.md](PRIVACY.md) for details.

---

## Giấy phép

Dự án được phát hành theo giấy phép **GNU General Public License v3.0 (GPL-3.0)**. Xem chi tiết trong file [LICENSE](LICENSE).

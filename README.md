# VietKey-RS

Bộ gõ tiếng Việt mã nguồn mở thế hệ mới viết bằng **Rust** — siêu nhẹ (**0 dependency ngoài**), độ trễ thấp, kết hợp lõi chuẩn xác của **UniKey** với trải nghiệm hiện đại của **EVKey**.

## Tính năng chính

### Lõi xử lý tiếng Việt (`crates/core` — thuần Rust, không phụ thuộc OS)
- **Kiểu gõ:** Telex, VNI và **Telex + VNI** song song (`InputMethod::TelexVni`).
- **Quy tắc đặt dấu:** Kiểu mới (`hoà`, `tuý`, `khoẻ`) và Kiểu cũ (`hòa`, `túy`, `khỏe`), tự động dịch chuyển dấu khi thêm/xóa ký tự.
- **Xử lý âm vị học đầy đủ:** `ươ`/`uơ` (`thuở` vs `thương`, `huơ` vs `hươu`), `uô`, `iê`, `yê`, `uyê`, `gi`, `qu`, `oao`/`oeo`, hoàn nguyên phím khi gõ đúp (`aaa`, `ddd`, `aww`, `ww`, `ass`, `a11`,...).
- **Kiểm tra chính tả & tự khôi phục từ tiếng Anh:** Tránh biến dạng `rust`, `async`, `window`, `buffer`, `firefox`, `workflow`, `wrong`, `core`, `theme`,...
- **Gõ tắt phụ âm nhanh (tùy chọn):** Phụ âm đầu `f→ph`, `j→gi`, `w→qu` (gõ đúp hoàn nguyên), phụ âm cuối `g→ng`, `h→nh`, `k→ch`.
- **Gõ tắt / Macro:** Hỗ trợ file `%APPDATA%\VietKey-RS\macros.txt` (`tu_tat=noi_dung`), giữ hoa/thường thông minh (`vn`→`Việt Nam`, `ko`→`không`, `Ko`→`Không`, `KO`→`KHÔNG`), hỗ trợ xuống dòng `\n` (và `\\n` nếu muốn in literal `\n`).
- **Chuyển đổi văn bản:** Cứu chữ quên bật dấu (`"tooi ddi hocj"` → `"tôi đi học"`), bỏ dấu tiếng Việt (NFC/NFD kể cả `đ/Đ`), `CHỮ HOA`, `chữ thường`, `Viết hoa đầu câu`.

### Ứng dụng Windows (`crates/windows-app` — Win32 Native, 0 crate ngoài)
- **An toàn & siêu nhẹ:** Hook `WH_KEYBOARD_LL` **zero-panic**, không cấp phát heap thừa trong hot-path, lọc sự kiện tự gửi bằng `dwExtraInfo` (`0x564B_5253`), chạy quyền tối thiểu `asInvoker` (không cần UAC).
- **Sửa lỗi gợi ý EVKey:** Tự phát hiện thanh địa chỉ Chromium/Edge/Brave/Firefox và Excel để chèn `U+200B` tránh dính chữ gợi ý.
- **Loại trừ ứng dụng (Exclude Apps):** Tự bỏ qua các game/terminal cấu hình sẵn (`valorant.exe`, `cs2.exe`, `windowsterminal.exe`,...).
- **Smart Switch:** Tự nhớ trạng thái V/E theo từng ứng dụng.
- **Game-Friendly Telex:** Bỏ qua phím lặp (`key repeat`) khi giữ `W/A/S/D` di chuyển trong game.
- **Cứu chữ & Clipboard Converter:** Phím tắt `Ctrl + Shift + F9` hoặc menu chuột phải System Tray → **Công cụ chuyển mã Clipboard**.
- **Phát hiện xung đột bộ gõ khác:** Cảnh báo nhẹ khi khởi động nếu UniKey / EVKey / OpenKey đang chạy song song.
- **Icon tối giản chuẩn EVKey & Float Badge:** Nền trong suốt chữ `V`/`E` sắc nét (chống răng cưa 4×4 SDF), tự đổi Trắng/Đen theo theme thanh Taskbar Windows 10/11 (hoặc chọn cố định trong Cài đặt), kèm Float Badge nổi gọn nhẹ khi chạy Fullscreen.
- **Giao diện cài đặt Native Win32:** DPI-aware (`PerMonitorV2`), font `Segoe UI`, Windows Common Controls v6, khởi động cùng Windows qua `HKCU\...\Run`.

## Phím tắt mặc định

| Phím tắt | Chức năng |
| --- | --- |
| `Ctrl + Shift` *(hoặc `Alt + Z`)* | Chuyển nhanh Tiếng Việt (`V`) / Tiếng Anh (`E`) |
| `Esc` *(khi đang gõ dở)* | Hoàn nguyên từ đang gõ về đúng chuỗi ASCII gốc |
| `Ctrl + Shift + F9` | Cứu đoạn văn bản bôi đen bị gõ nhầm khi quên bật tiếng Việt |
| Click trái icon khay | Chuyển nhanh `V` / `E` |
| Double-click icon khay | Mở cửa sổ **Cài đặt** |
| Click phải icon khay | Menu tùy chỉnh nhanh & Công cụ Clipboard |

## Đường dẫn dữ liệu người dùng (Windows)

- Cấu hình: `%APPDATA%\VietKey-RS\config.ini`
- Bảng gõ tắt (Macro): `%APPDATA%\VietKey-RS\macros.txt`

## Build & Kiểm thử

```bash
# Chạy toàn bộ unit tests
cargo test --workspace

# Kiểm tra lint nghiêm ngặt
cargo clippy --workspace --all-targets -- -D warnings

# Build bản phát hành (trên Windows sẽ tự nhúng icon .ico, app.manifest và VERSIONINFO)
cargo build --release -p windows-app
```

## Minh bạch & Bảo mật

- **Zero external dependencies:** Toàn bộ workspace chỉ sử dụng thư viện chuẩn Rust (`std`) và Win32 API công khai — dễ kiểm toán mã nguồn.
- **Binary Hygiene:** Không nén UPX, không làm rối mã (obfuscation), nhúng đầy đủ `VERSIONINFO` và `app.manifest`.
- Xem chi tiết quy trình ký số Authenticode, SignPath.io và hướng dẫn báo cáo False Positive tại [SECURITY_AND_SIGNING.md](SECURITY_AND_SIGNING.md).

## Giấy phép

Phát hành theo giấy phép **GNU General Public License v3.0 (GPL-3.0-or-later)** — xem chi tiết tại [LICENSE](LICENSE).

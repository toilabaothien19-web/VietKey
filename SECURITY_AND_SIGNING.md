# Security, Binary Hygiene & Code Signing

Vì bộ gõ tiếng Việt cần sử dụng `SetWindowsHookExW(WH_KEYBOARD_LL)` và `SendInput` để hoạt động trên toàn hệ thống Windows, các phần mềm diệt virus (AV) hoặc Anti-Cheat đôi khi có thể cảnh báo nhầm (False Positive). Tài liệu này mô tả các biện pháp bảo mật và quy trình ký số chuẩn Authenticode của **VietKey-RS**.

## 1. Cam kết minh bạch & vệ sinh mã nhị phân (Binary Hygiene)

- **Không có dependency bên thứ ba:** Cả `vietkey-core` và `windows-app` chỉ sử dụng Rust `std` và Win32 API chính thống.
- **Không thu thập / gửi dữ liệu mạng:** Ứng dụng hoạt động hoàn toàn offline (không mở socket, không gọi API mạng).
- **Không nén UPX / không obfuscate:** Tuyệt đối giữ nguyên cấu trúc PE chuẩn để AV dễ phân tích hành vi.
- **Chạy quyền tối thiểu:** `app.manifest` khai báo `requestedExecutionLevel level="asInvoker" uiAccess="false"`, không yêu cầu quyền Administrator (Autostart chỉ ghi vào `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`).
- **Tách biệt sự kiện tự gửi:** Mọi sự kiện `SendInput` đều gắn hằng số `dwExtraInfo = 0x564B_5253` (`"VKRS"`) để hook bỏ qua, tránh vòng lặp vô hạn.
- **Metadata đầy đủ:** `build.rs` nhúng `VERSIONINFO` (`ProductName`, `FileDescription`, `CompanyName`, `LegalCopyright`, `OriginalFilename`, `FileVersion`), icon `.ico` và `app.manifest` vào bản build Windows.
- **Zero-panic hook:** Không sử dụng các hàm có thể gây crash/treo bàn phím bên trong callback `WH_KEYBOARD_LL`.

## 2. Ký số Authenticode (Khuyến nghị: SignPath.io / Azure Trusted Signing)

### Phương án A: SignPath.io (Miễn phí cho dự án mã nguồn mở)
1. Đăng ký tài khoản **SignPath Foundation** tại <https://signpath.io/open-source> cho repo GitHub công khai.
2. Đảm bảo repo có đầy đủ `LICENSE` (GPL-3.0), `README.md`, và build hoàn toàn tái lập từ GitHub Actions (`.github/workflows/build-windows.yml`).
3. Cấu hình GitHub Secrets do SignPath cung cấp (`SIGNPATH_API_TOKEN`, `SIGNPATH_ORG_ID`, `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_SIGNING_POLICY_SLUG`) và ký file `.exe` + installer trước khi phát hành release.

### Phương án B: Azure Trusted Signing hoặc chứng chỉ OV/EV
Ký bằng `signtool.exe` với **SHA-256** và **RFC 3161 Timestamp**:

```powershell
signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 `
  /f path\to\certificate.pfx /p $env:CODESIGN_PASSWORD `
  target\x86_64-pc-windows-msvc\release\windows-app.exe

signtool verify /pa /v target\x86_64-pc-windows-msvc\release\windows-app.exe
```

## 3. Kiểm định trước khi phát hành (Pre-Release Verification)

1. Kiểm tra mã băm SHA-256 của bản build (workflow CI tự in ra sau khi build):
   ```powershell
   Get-FileHash -Path windows-app.exe -Algorithm SHA256
   ```
2. Tải file `.exe` lên **VirusTotal** (<https://www.virustotal.com>) để rà soát trước khi tạo GitHub Release.
3. Ghi rõ SHA-256 checksum trong ghi chú phát hành (Release Notes).

## 4. Báo cáo False Positive cho Microsoft Defender

Nếu Windows Defender / SmartScreen cảnh báo nhầm bản build mới:
1. Truy cập **Microsoft Security Intelligence – Submit a file for malware analysis**: <https://www.microsoft.com/en-us/wdsi/filesubmission>
2. Chọn loại **Software developer** → tải lên file `.exe` bị gắn cờ.
3. Chọn **Incorrectly detected as malware/PUA**, cung cấp đường dẫn mã nguồn GitHub công khai và mô tả rõ đây là bộ gõ tiếng Việt mã nguồn mở viết bằng Rust sử dụng `WH_KEYBOARD_LL` + `SendInput`.
4. Nếu sử dụng AV khác (Avast, Kaspersky, Bitdefender, ESET...), gửi kèm link repo + SHA-256 qua cổng báo cáo False Positive của hãng tương ứng.

## 5. Báo cáo lỗ hổng bảo mật

Nếu bạn phát hiện lỗi bảo mật hoặc hành vi bất thường, vui lòng mở **Security Advisory** hoặc **Issue** trên GitHub repository của dự án.

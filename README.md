# 🧂 Làng muối Bình Định 2026 — `binhdinh-salt-village`

Website hỗ trợ diêm dân các làng muối Bình Định sau **mùa mưa lũ 2026**.

## 🌊 Vấn đề

Tháng 11/2026, mưa lũ và bão số 9, số 10 đổ bộ Quy Nhơn – Phù Cát – Hoài Nhơn đã phá hủy nặng nề các làng muối **Cát Minh, Cát Khánh** (huyện Phù Cát): ruộng muối ngập bùn, kho muối tan mất trắng, bờ vùng sạt lở. Lũ sông Kôn dâng cao tràn vào vùng muối ven đầm Thị Nại (Tuy Phước), xói lở bờ biển Cát Tiến lấn vào ruộng muối Cát Hải, mất điện diện rộng 3–7 ngày làm tê liệt bơm nước. Hàng trăm hộ diêm dân mất sinh kế và cần kênh kết nối tiêu thụ muối để phục hồi.

**Cập nhật: 09/11/2026** · ⚠️ Dữ liệu mô phỏng – cập nhật 09/11/2026

## ✨ Tính năng

- **5 làng muối**: Cát Minh, Cát Khánh, Cát Hải (Phù Cát), Xuân Tự (Tuy Phước, ven đầm Thị Nại), Nhơn Hải (Quy Nhơn) — hộ dân, diện tích, sản lượng 2026, mức thiệt hại do mưa lũ 2026.
- **Lịch sản xuất theo mùa**: 12 tháng — mùa nắng làm muối (tháng 1–8, cao điểm 3–5), mùa mưa lũ 2026 ngừng sản xuất và khắc phục thiệt hại (tháng 9–12), bấm từng tháng để xem chi tiết.
- **Form kết nối tiêu thụ**: thương lái/doanh nghiệp/nhà hảo tâm đăng ký thu mua muối hoặc hỗ trợ khắc phục lũ — lưu `localStorage`, hiển thị danh sách, xóa từng đăng ký.
- **Bản đồ SVG**: vị trí 5 làng muối trên sơ đồ mô phỏng Phù Cát – Tuy Phước – Quy Nhơn, bấm điểm để xem thông tin (hỗ trợ bàn phím).
- Dữ liệu tải từ `data/mock.json` bằng `fetch`, UI tiếng Việt, responsive 375px và 1440px, trang 404 có hotline HTK.

## 🛠️ Công nghệ

- **Rust và WebAssembly** xử lý dữ liệu, hiển thị, biểu mẫu và tương tác bàn phím. HTML và CSS giữ bố cục cũ.
- `localStorage` cho form kết nối tiêu thụ
- SVG thuần cho bản đồ
- Deploy tĩnh trên **Vercel** (`cleanUrls`, `trailingSlash: false`)

## 🚀 Cách chạy local

Các tệp trình duyệt đã được biên dịch sẵn. Dùng máy chủ HTTP để tải WebAssembly và dữ liệu mẫu.

```bash
npx serve .
# hoặc
python -m http.server 8000
```

## Biên dịch và kiểm thử

Dùng Rust stable và PowerShell. Mã nguồn nằm ở `src/lib.rs` và `src/browser.rs`. Mỗi lần thay đổi mã Rust cần chạy lại `build.ps1` để cập nhật `app.js` và `app_bg.wasm`.

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.132 --locked
cargo test --locked
./build.ps1
```

Mở trang chủ. Kiểm tra lịch mặc định tháng 11, chọn một tháng khác, dùng phím Enter hoặc Space trên bản đồ rồi thử thêm và xóa một đăng ký sau khi tải lại trang. Danh sách tiếp tục dùng khóa `htk_salt_village_connections_2026` trên chính trình duyệt đó. Nếu dữ liệu cũ hỏng, ứng dụng báo lỗi và giữ nguyên bản ghi để tránh mất dữ liệu.

## 🔗 Deploy

- Vercel: https://binhdinh-salt-village.vercel.app
- GitHub: https://github.com/shirmtry/binhdinh-salt-village

## 📞 Liên hệ HTK – 0396241674 – 09/11/2026

- Tác giả: **HTK**
- Hotline/Zalo: **0396241674** — [tel:0396241674](tel:0396241674) · [https://zalo.me/0396241674](https://zalo.me/0396241674)
- Email: [htk.contact@gmail.com](mailto:htk.contact@gmail.com)

© 2026 HTK · Hotline/Zalo: 0396241674 · Email: htk.contact@gmail.com

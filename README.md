# napi-rs-template

Template สำหรับเขียน Node.js native library ด้วย Rust ([napi-rs](https://napi.rs) v3)

## ใช้งาน

```bash
npm install
npm run build:debug   # build เร็ว (dev)
npm run build         # build release
npm test              # Rust unit tests + JS tests
```

## โครงสร้าง

| ไฟล์ | หน้าที่ |
|---|---|
| `src/lib.rs` | โค้ด Rust + ตัวอย่าง fn, error, async, object, class + unit tests |
| `__test__/*.test.mjs` | ทดสอบจากฝั่ง JS (`node --test`, ไม่ต้องลง lib เพิ่ม) |
| `build.rs` | napi-build + ให้ `cargo test` link ได้โดยไม่มี Node |
| `index.js` / `index.d.ts` | สร้างอัตโนมัติตอน build (gitignored) |

## ทำไม target ไม่โต

- `Cargo.toml` profiles: dependency ไม่มี debug info, โค้ดเราเก็บแค่ line tables
- `.cargo/config.toml`: ปิด incremental cache (ส่วนที่โตทุกครั้งที่แก้โค้ด) — ลบบรรทัด `CARGO_INCREMENTAL` ถ้าอยาก rebuild เร็วกว่า
- ถ้า target ยังใหญ่: `cargo clean` หรือ `python3 ~/.claude/skills/rust-target/scripts/target-doctor.py clean . --yes`

Alias: `cargo c` (check), `cargo t` (test), `cargo lint` (clippy)

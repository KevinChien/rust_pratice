# KVStore

簡單的 key-value store 範例專案，使用 Rust 實作。

## 使用方式

### 直接執行
```bash
cargo run
```

### 發佈作為 Crate
你可以將這個專案打包並發佈到 crates.io。

1. **打包專案（生成 .crate 檔案，不上傳）**
```bash
cargo package
```

2. **模擬發佈（dry-run，檢查 metadata、版本等）**
```bash
cargo publish --dry-run
```
會檢查 `Cargo.toml` 的必要欄位：
- name
- version
- authors
- edition

可選欄位：description、license、repository 等

確保專案可以順利發佈，dry-run 不會真的上傳。

3. **真正發佈到 crates.io**
```bash
cargo login <YOUR_TOKEN>  # 登入你的 crates.io 帳號
cargo publish
```
> 注意：每次發佈版本號必須比之前高。

### 生成可執行檔（Release Binary）
Rust 可以直接編譯成原生可執行檔，類似 Python 打包成 .exe。
```bash
cargo build --release
```
編譯完成後可執行檔位置：
- Linux / macOS: `target/release/hello_world`
- Windows: `target\release\hello_world.exe`

不需要安裝 Rust 或 Python runtime。

#### 減小可執行檔大小（可選）
```bash
strip target/release/hello_world  # Linux
```

#### 交叉編譯（Cross-platform）
如果想在不同平台上生成可執行檔：
```bash
# Windows 64-bit
cargo build --release --target x86_64-pc-windows-gnu

# macOS
cargo build --release --target x86_64-apple-darwin

# Raspberry Pi / ARM
cargo build --release --target armv7-unknown-linux-gnueabihf
```

這樣，你就可以：
- 發佈成 crate，讓其他人直接 `cargo add kvstore` 使用
- 生成跨平台的獨立執行檔，用於分發或部署


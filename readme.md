# 抽卡機率計算

一個基於 Rust 實作並編譯至 WebAssembly 的高精度、高效能抽卡機率計算引擎。

## 專案簡介

本專案旨在解決抽卡機率計算中，因多次卷積（Convolution）所導致的浮點數累積誤差問題。
透過 Rust 的強大效能與精確數值計算庫，為前端網頁與輔助工具提供精準且流暢的計算核心。

### 核心特色

1. **高精度數值計算**：採用 `malachite` 的任意精度有理數（`Rational` / `Natural`）進行底層運算，確保在多次保底與卷積計算後仍能保持 100% 的數學精確度，最後輸出時才轉換為 `f64`。
2. **演算法優化**：
   - **大整數打包卷積** (`convolve.rs`)：將多項式係數以固定位元偏移（Bit Offset）打包成超大整數，利用底層大數乘法優化，大幅提升卷積效率。
   - **最小成本優先合併** (`operate_all`)：使用最小堆疊（Min-Heap）策略優先合併較小的分布，類似哈夫曼編碼（Huffman）的合併思路，降低計算中期的記憶體膨脹。
   - **重複卷積快速分解** (`power_decompose`)：優化同分布重複卷積的次數，避免線性次數的重複運算。
3. **WebAssembly 支援**：結合 `wasm-bindgen` 與 `tsify`，編譯後會自動生成對應的 JavaScript 接口與 TypeScript 類型定義，便於前端開發者直接引入。

---

## 支援遊戲與機制

目前已為以下遊戲的抽卡規則進行建模：

- **鳴潮 (Wuthering Waves)**：角色池（含軟/硬保底、大小保底）、武器池。
- **崩壞：星穹鐵道 (Honkai: Star Rail)**：角色池與光錐池（各自獨立的保底曲線與機率模型）。
- **明日方舟：終末地 (Arknights Endfield)**：包含複雜的 Pity 遞增與 Spark（定抽兌換/天井）機制。

有關詳細的數學模型推導、公式以及大小保底機制，請參閱：[抽卡機制說明文件](gacha-compute.md)

---

## 開發與建置

### 前置準備

請確保您的開發環境已安裝 Rust 與 `wasm-pack`：

```bash
# 安裝 wasm-pack
cargo install wasm-pack
```

### 編譯 WebAssembly

將專案編譯為可用於前端/Node.js 環境的 npm 套件：

```bash
wasm-pack build --target bundler
```

編譯產物會輸出至根目錄的 `pkg/` 中。

### 執行測試與 Demo

專案內含一個簡單的 CLI Demo，可用於驗證計算結果：

```bash
cargo run
```

---

## 授權條款

本專案採用 [MIT](license-mit) 與 [Apache 2.0](license-apache) 授權。

# Motexd
一個現代化的中文 latex 專案管理器

## 功能專注點
1. 中文使用者的使用體感
2. 現代化專案整齊的目錄

## 已實現功能
1. `Motexd.toml` 對專案進行設定
2. `motexd new project_name` 建立專案
3. `motexd build` 編譯 latex

## P0 優先修正
1. `motexd build` 不依賴 latexmk
2. 精確管理 相對、絕對路徑

## 預計實現功能
1. `motexd init` 建立專案
2. `motexd build --watch` 編譯 latex
3. `motexd display` 轉換成標準 `.latexmkrc`
4. `Motexd.lock` 鎖定版本
6. `motexd add PACKAGE @VERSION` 添加依賴
7. `motexd new --template TEMPLATE_NAME` 透過模板建立
8. `motex check` 檢查常見錯誤(如中英半形全形透號混用)
9. 清晰明瞭的 `logger`

## 看狀況可能實現
1. 0 依賴 `Texlive` 透過直接溝通 `CTAN` 做一個類似 `.venv` 的環境
2. 整合其他 latex lsp 做及時顯示錯誤

## 標準專案目錄
```
project/
├── motexd/                 # [隱藏] 編譯中間產物 (.aux, .log, .bbl)，Git 自動忽略
│   └── motexd_prelude.tex  # 由 motexd 管理的設定檔內容 (usepackage)
├── dist/                   # 最終輸出的乾淨 PDF 存放處 (例如 dist/main.pdf)
├── src/                    # 所有原始碼與資源的統一根目錄
│   ├── main.tex            # 主文件
│   ├── sections/           # 各章節子文件 (chapter1.tex...)
│   ├── assets/             # 圖片、數據圖表 (fig1.png...)
│   └── references.bib      # 文獻庫
├── .gitignore              # 預設排除 .motexd/ 與暫存檔
├── Motexd.toml             # 專案設定檔
└── Motexd.lock             # 依賴版本鎖定檔
```

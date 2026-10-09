# 目的
Verilog / VHDL を解析し、言語に依存しない共通の回路 IR に変換するツール群を Rust で作る。
最終的には、階層抽出・Lint・フォーマッタ・LSP まで支えることを目指す。

# 背景
学びながら少しずつ育てていくプロジェクト。
最初は Verilog-2005 と VHDL-2008 を対象にし、SystemVerilog などには後から対応する。

# ライセンス

次のどちらかを選んで利用できます。

- Apache License, Version 2.0([LICENSE-APACHE](LICENSE-APACHE))
- MIT License([LICENSE-MIT](LICENSE-MIT))

## コントリビューション

特に明示しない限り、あなたが本プロジェクトに意図的に提出したコントリビューションは、
Apache-2.0 ライセンスの定義に従い、追加の条件なしに上記のデュアルライセンスで提供されるものとします。

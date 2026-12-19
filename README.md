# 前準備
リポジトリルートに、 `musics`, `original_musics`, `thumbnails` ディレクトリをそれぞれ作成する。
1. 楽曲ファイルを original_musics の下に配置する。
2. tool/transcoder の下に bin ディレクトリを配置し、その下に ffmepeg.exe を配置する。
3. tools/transcoder と tools/mp3_metadata_extractor をそれぞれ実行する

# サーバの起動
事前に `sudo tailscale serve --bg 8080` を実行し、 tailscale でホスティングする。
リポジトリルートの build_and_run.bat を実行する。 typescript のコンパイルまでやってくれる。

# typescript 用のリンタ、フォーマッタ
1. `package.json` のパッケージをインストールする。
2. VSCode に [ESLint](https://marketplace.visualstudio.com/items?itemName=dbaeumer.vscode-eslint) と [Prettier](https://marketplace.visualstudio.com/items?itemName=esbenp.prettier-vscode) の拡張をインストールする。
3. VSCode の設定画面を開き (Ctrl + ,)、設定画面右上のファイルマークから json ファイルを開く。
4. 以下の設定を追加してVSCode を再起動する。
```json
"[typescript]": {
        "editor.defaultFormatter": "esbenp.prettier-vscode"
    },
    "editor.codeActionsOnSave": {
        "source.fixAll.eslint": "always"
    }
```

.editorconfig も用意しているので、 VSCode には editorconfig の拡張を入れておくこと。

# アドレス変更時の対応
アドレスが変わったときは `server_config.json` 内の `address` メンバを変更する。
末尾にスラッシュがつかないように注意すること。
`server_config.json` は .gitignore されているので、server_config_sample.json をコピーする形でリポジトリルートに作成すること。

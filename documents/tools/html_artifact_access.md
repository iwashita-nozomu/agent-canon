<!--
@dependency-start
contract reference
responsibility Documents local-browser access for remote HTML artifacts.
upstream design ../experiments/result-log-retention-and-visualization.md defines visual artifact retention.
upstream design ../experiments/experiment-report-style.md defines experiment report layout.
upstream design ../contracts/server-host-contract.md defines SSH/HPC/container host assumptions.
@dependency-end
-->

# HTML Artifact Access

既存の SSH 設定と標準コマンドを使う。閲覧を許された report 専用ディレクトリ
だけを配信し、機密データ・親ディレクトリ・無関係なファイルを公開しない。

HPC のホスト上で report が見える場合は、そこで次を実行する。

```bash
python3 -m http.server 8765 --bind 127.0.0.1 --directory /approved/report-dir
```

ローカル PC では SSH の既存 host alias を指定する（例の hpc を置き換える）。

```bash
ssh -N -o ExitOnForwardFailure=yes -L 127.0.0.1:8765:127.0.0.1:8765 hpc
```

ブラウザで `http://127.0.0.1:8765/report.html` を開く。終了時に両プロセスを停止する。
container 内だけで見える場合は既存の承認済み private mount を使うか、
SSH ホスト上の承認済み一時ディレクトリへ report と必要な素材だけをコピーして
同じ loopback 経路で閲覧する。既存の承認済み隔離ネットワークで HPC ホストから
container IP に到達できる場合は、server の `--bind` をその IP、SSH の forward 先を
同じ IP に替えて直接閲覧できる。ホスト側に新しい公開ポートを作らない。

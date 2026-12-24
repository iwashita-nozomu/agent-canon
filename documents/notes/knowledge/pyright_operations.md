# Pyright Operations
<!--
@dependency-start
contract reference
responsibility Documents Pyright Operations for this repository.
upstream design README.md notes lifecycle index
@dependency-end
-->


## Config

設定・対象・例外は [型チェッカ規約](../../conventions/python/07_type_checker.md) が正本です。

## Baseline Run

構成の拡大前に repo root で既定チェックを実行し、baseline を確認します。

## Targeted Run

必要に応じ touched path を追加し、大きな変更は両方の結果を残します。

## Recording

未解消の理由・範囲は task または review に、抑制理由はコード直前に示します。

## Common Failures

CLI は成功し Pylance だけ import が解決しなければ interpreter を確認します。
`exclude` で編集中の module を loose file にしないでください。

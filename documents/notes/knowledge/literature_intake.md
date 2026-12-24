# Literature Intake
<!--
@dependency-start
contract reference
responsibility Documents Literature Intake for this repository.
upstream design README.md notes lifecycle index
@dependency-end
-->


## 目的

文献の主張と、後から確かめられる参照箇所を一緒に残します。

## 基本方針

標準文献を先に探し、本文中の主張の近くに `Source:`。実験観測は `Observation:`、自分の解釈は `Consideration:` / `Idea:`。

## PDF を読む順番

表紙・目次から使う節を見つけ、その前後 1–2 ページを読む。

## まず探すとよいもの

定義、主定理、誤差、アルゴリズム、データ構造、制約・前提。

## PDF 以外を優先できるもの

HTML を先に使い、TeX/arXiv source は式や定理番号に。PDF だけなら節・ページを明記。

## 実務上のコツ

著者・年・題名と必要なら local path、ページ・式番号・章を記録。複数文献は役割を分ける。

## よくある失敗

末尾の文献一覧だけに頼る、文献と自分の観測を混同する、未読資料に依存する。

## 使いやすい書き方

- `Source: Holtz 2010, p. 58, Eq. (4.5)`
- `Source: Murarasu 2013, p. 43-49`
- `Observation: partial JSON の集計結果に基づく`
- `Consideration: 上の 2 つから、この project では保持戦略が支配的だと考える`

## References

この template の `references/` には、上の例で使う PDF 本体は同梱していません。
外部文献を追加する場合は、[references/README.md](../../../references/README.md) の方針に従って source、取得日、
利用範囲を記録します。

- Markus Holtz, Sparse Grid Quadrature in High Dimensions with Applications in Finance and Insurance, 2010
- Adina-Eliza Murarasu, Advanced Optimization Techniques for Sparse Grids on Modern Heterogeneous Systems, 2013

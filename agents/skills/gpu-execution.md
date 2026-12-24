<!--
@dependency-start
contract skill
responsibility Routes GPU usage through project-owned commands.
upstream design experiment-lifecycle.md project-owned experiment artifact boundary
downstream design ./environment-maintenance.md consumes the ordinary GPU execution route
downstream design ../../tools/README.md project execution guidance
downstream implementation ../../.codex/personal/skills/gpu-execution/SKILL.md Codex discovery shim
@dependency-end
-->

# gpu-execution

プロジェクトの規定 Make/Compose または既存ジョブスケジューラで実行する。CUDA の device 選択・予約・資源制限はその実行系が所有し、AgentCanon は仲介しない。

事前の GPU probe は不要。失敗時はエラーから必要な原因を調べる。他者の計算を停止したり、指定 GPU を無断で拡大したりしない。GPU 使用の主張は実行結果を根拠にする。

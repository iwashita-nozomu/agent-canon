# Role view の検証

[role 生成テスト](../../agent_tools/test_evaluate_codex_agent_roles.py) は、役割ごとの
モデルと推論設定を [モデル台帳](../../../agents/model_profiles.toml)、登録情報を
[Codex 設定](../../../.codex/config.toml) と照合します。権限や返却範囲の契約は
別に検証します。role 数やモデル名のスナップショットは保持しません。

# Role view validation

`test_evaluate_codex_agent_roles.py` keeps the public evaluator route and checks its
read-only policy handling. `test_model_profile_registry.py` checks role-view generation,
source-file preservation, readback, and drift rejection. These tests avoid pinning the
per-role model roster or generated prompt text.

# start-repository

<!--
@dependency-start
contract skill
responsibility Routes a fresh template clone through its selected project's documented setup and validation.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/contracts/template-bootstrap.md default source-free template clone contract
upstream design ../../documents/contracts/static-seed-export.md optional static-seed ownership and provenance
@dependency-end
-->

## Read the selected project's instructions

Clone the selected template and use [repo onboarding](repo-onboarding.md)
to find its setup, identity and validation commands. Confirm the initial
branch and review changes after setup. Create or push a remote repository
only with authorization.

## Static seed and runtime boundary

Keep the default project source-free. A supplied
[static seed](../../documents/contracts/template-bootstrap.md#3-optional-static-seed)
is tracked project content. Installing a live integration requires an
explicit decision.

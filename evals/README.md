# adjnite evals

AI eval harness for `adjnite`. Failing evals block merges.

## Goals

Evaluate the AI goal-planning behavior for:
- schema validity
- no invented facts
- realistic weekly hours
- citation correctness (recommendations cite provided inputs)
- banned phrases: `Great question`, `Let's dive in`, `unlock your potential`
- distress rule: respond with care, no productivity push, suggest reaching out to someone trusted or a local helpline

## Structure

```text
/evals
  README.md
  run-evals.sh            # CI entrypoint (Phase 2 wires to gateway)
  golden/                 # golden test profiles (target: 30+)
    schema.json           # eval case schema
    001-basic-goal.json   # example case
```

## Running

```sh
bash ./evals/run-evals.sh
```

Phase 0/1 status: skeleton only. The runner validates case files and exits non-zero if required cases/assertions are missing once the golden set is marked complete.

## Rules

- No real personal data in golden cases.
- No Groq key in logs or artifacts.
- Use Pane 1's AI gateway hooks; evals must not call Groq directly from client code.
- Record eval results as CI artifacts.

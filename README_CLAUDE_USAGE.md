# How to Use with Claude Code

## Recommended Workflow

1. Create new empty repository.

```bash
mkdir indodax-ai-trading-bot
cd indodax-ai-trading-bot
```

2. Copy all `.md` files from this pack into the root.

3. Start Claude Code from the root directory.

4. Paste the content of `PROMPT_START_PROJECT.md`.

5. Ask Claude to work phase by phase.

## Suggested Follow-Up Prompts

### After Bootstrap

```text
Please implement Phase 1 from TASKS.md. Keep scope limited. After finishing, show changed files and commands to test.
```

### After Backend Skeleton

```text
Please implement the database migrations from DATABASE_SCHEMA.md and wire the API to PostgreSQL using SQLx.
```

### After Risk Engine

```text
Please add unit tests for all risk engine rejection cases: kill switch, pair not allowed, missing stop loss, missing take profit, max position exceeded, and spread exceeded.
```

### After Dashboard

```text
Please polish the dashboard UX using Ant Design best practices. Make paper/live mode obvious and add confirmation modal for emergency stop.
```

### Before Real Indodax

```text
Before implementing real Indodax trading, review the current safety gates and confirm live trading cannot happen unless all explicit flags are enabled.
```

## Best Practice

Do not ask Claude to build all production features at once.

Use small phases.

Review code after each phase.

Run tests after each phase.

Keep live trading disabled until the paper trading journal is stable.


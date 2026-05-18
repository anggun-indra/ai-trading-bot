# AI Council Specification

## Purpose

AI council reviews trade candidates and provides structured votes.

AI council does not execute trades.

## Agents

### 1. Technical Analyst Agent

Checks:

- trend
- momentum
- support/resistance
- indicator alignment
- signal quality

### 2. Risk Reviewer Agent

Checks:

- risk/reward
- volatility
- position size
- stop loss distance
- take profit realism

### 3. Market Regime Agent

Classifies market:

- trending
- ranging
- high volatility
- low liquidity
- unclear

### 4. Sentiment Agent

Optional for future.

Checks news/sentiment only if data exists.

If no data exists, must say insufficient data.

### 5. Skeptic Agent

Tries to reject weak trades.

Looks for:

- false breakout
- overfitting
- bad liquidity
- bad risk/reward
- unclear setup

## Strict JSON Output

Each agent must return:

```json
{
  "agent": "technical_analyst",
  "vote": "approve",
  "confidence": "0.68",
  "reason": "EMA trend is positive and volume confirms momentum.",
  "warnings": [],
  "constraints": {}
}
```

Valid votes:

```text
approve
reject
abstain
```

## Aggregation Rule

Initial MVP aggregation:

```text
approve if:
- at least 3 approve
- risk reviewer does not reject
- skeptic does not reject with confidence >= 0.70
- average confidence >= 0.60
```

But risk engine still validates after aggregation.

## Failure Rules

Treat as reject when:

- invalid JSON
- missing vote
- invalid confidence
- empty reason
- timeout
- LLM provider error

## Mock AI Council

For MVP, implement mock agents that return deterministic responses.

This allows building UI and backend flow before real LLM integration.

## Prompt Template

System:

```text
You are an AI trading review agent. You do not execute trades. You only review a proposed trade and return strict JSON. You must be conservative and risk-aware.
```

User:

```text
Review this trade candidate.

Pair: {{pair}}
Side: {{side}}
Entry: {{entry_price}}
Stop Loss: {{stop_loss}}
Take Profit: {{take_profit}}
Strategy: {{strategy_name}}
Indicators:
{{indicators_json}}

Return strict JSON only.
```

## Real LLM Integration Later

Create provider abstraction:

```rust
trait LlmClient {
    async fn complete_json(&self, request: LlmRequest) -> Result<serde_json::Value>;
}
```

Providers:

- OpenAI-compatible
- DeepSeek
- Qwen
- local mock


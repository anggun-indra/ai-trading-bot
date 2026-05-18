//! Council orchestration — runs agents, aggregates votes.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::agents::*;
use super::AgentResponse;
use domain::enums::*;
use domain::types::*;

/// Council review result.
#[derive(Debug, Clone)]
pub struct CouncilResult {
    pub signal_id: Uuid,
    pub final_vote: CouncilVote,
    pub confidence_avg: f64,
    pub agents: Vec<AgentResponse>,
    pub reviewed_at: DateTime<Utc>,
    pub consensus_reached: bool,
}

/// The council — orchestrates multiple agents and aggregates votes.
pub struct Council {
    agents: Vec<Box<dyn Agent>>,
}

impl Council {
    pub fn new() -> Self {
        let mut c = Self { agents: Vec::new() };
        c.agents.push(Box::new(MarketRegimeAgent::default()));
        c.agents.push(Box::new(RiskLimitAgent::default()));
        c.agents.push(Box::new(TechnicalQualityAgent::default()));
        c
    }

    pub fn with_agents(agents: Vec<Box<dyn Agent>>) -> Self {
        Self { agents }
    }

    /// Review a signal with all agents.
    pub async fn review(&self, signal: &TradingSignal, ticker: Option<&Ticker>) -> CouncilResult {
        let mut responses = Vec::with_capacity(self.agents.len());

        for agent in &self.agents {
            let response = agent.review(signal, ticker).await;
            tracing::info!(
                agent = %agent.name(),
                vote = ?response.vote,
                confidence = response.confidence,
                "agent reviewed signal"
            );
            responses.push(response);
        }

        // Aggregate votes
        let approve_count = responses
            .iter()
            .filter(|r| r.vote == CouncilVote::Approve)
            .count();
        let reject_count = responses
            .iter()
            .filter(|r| r.vote == CouncilVote::Reject)
            .count();

        let final_vote = if reject_count > approve_count {
            CouncilVote::Reject
        } else if approve_count > reject_count {
            CouncilVote::Approve
        } else {
            CouncilVote::Abstain
        };

        let total_confidence: f64 =
            responses.iter().map(|r| r.confidence).sum::<f64>() / responses.len() as f64;

        let consensus_reached =
            approve_count == self.agents.len() || reject_count == self.agents.len();

        CouncilResult {
            signal_id: signal.id,
            final_vote,
            confidence_avg: total_confidence,
            agents: responses,
            reviewed_at: Utc::now(),
            consensus_reached,
        }
    }
}

impl Default for Council {
    fn default() -> Self {
        Self::new()
    }
}

/// Mock council — uses built-in agents, no external API calls.
pub type MockCouncil = Council;

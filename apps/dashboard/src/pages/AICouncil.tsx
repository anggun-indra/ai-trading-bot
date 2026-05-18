import { Card, Typography, Tag, Space, Alert, Spin, Descriptions, Badge } from 'antd';
import { RobotOutlined, CheckCircleOutlined, CloseCircleOutlined } from '@ant-design/icons';
import { useApi } from '../api/client';

const { Title, Text } = Typography;

interface CouncilAgent {
  agent: string;
  vote: string;
  confidence: number;
  reason: string;
}

interface CouncilReview {
  signal_id: string;
  final_vote: string;
  confidence_avg: number;
  consensus_reached: boolean;
  agents: CouncilAgent[];
  reviewed_at: string;
}

interface SignalWithReview {
  id: string;
  pair: string;
  direction: string;
  ai_reviewed: boolean;
  ai_vote: string | null;
  created_at: string;
}

export default function AICouncil() {
  const { data: signals } = useApi<{ signals: SignalWithReview[]; count: number }>('/signals');

  // Get signals that have been reviewed
  const reviewedSignals = signals?.signals.filter(s => s.ai_reviewed) ?? [];

  return (
    <div>
      <Title level={4}>AI Council</Title>

      <Alert
        message="AI Council is in mock mode"
        description="The council uses rule-based agents for review. Connect ANTHROPIC_API_KEY to enable real LLM-powered review."
        type="info"
        showIcon
        style={{ marginBottom: 24 }}
      />

      <Card title={<Space><RobotOutlined /> Council Agents</Space>} style={{ marginBottom: 24 }}>
        <Space direction="vertical" style={{ width: '100%' }}>
          <AgentCard
            name="Market Regime Agent"
            description="Monitors volatility and market regime conditions. Rejects signals during extreme volatility."
            status="active"
          />
          <AgentCard
            name="Risk Limit Agent"
            description="Validates position sizes and risk parameters against configured limits."
            status="active"
          />
          <AgentCard
            name="Technical Quality Agent"
            description="Checks signal quality based on indicator coverage and feature completeness."
            status="active"
          />
        </Space>
      </Card>

      {/* Recent Reviews */}
      {reviewedSignals.length > 0 && (
        <Card title={<Space><Badge count={reviewedSignals.length} /> Recent AI Reviews</Space>}>
          <Space direction="vertical" style={{ width: '100%' }}>
            {reviewedSignals.slice(0, 5).map(signal => (
              <ReviewCard key={signal.id} signalId={signal.id} signal={signal} />
            ))}
          </Space>
        </Card>
      )}
    </div>
  );
}

function AgentCard({ name, description, status }: { name: string; description: string; status: string }) {
  return (
    <Card size="small">
      <Space style={{ width: '100%', justifyContent: 'space-between' }}>
        <div>
          <Text strong>{name}</Text>
          <br />
          <Text type="secondary" style={{ fontSize: 12 }}>{description}</Text>
        </div>
        <Tag color={status === 'active' ? 'green' : 'default'}>{status.toUpperCase()}</Tag>
      </Space>
    </Card>
  );
}

function ReviewCard({ signalId, signal }: { signalId: string; signal: SignalWithReview }) {
  const { data: review, isFetching } = useApi<CouncilReview>(`/council/review/${signalId}`);

  const getReviewName = (agent: string): string => {
    const names: Record<string, string> = {
      market_regime_agent: 'Market Regime',
      risk_limit_agent: 'Risk Limit',
      technical_quality_agent: 'Technical Quality',
    };
    return names[agent] ?? agent;
  };

  const getVoteColor = (vote: string): 'success' | 'error' | 'default' => {
    if (vote === 'approve') return 'success';
    if (vote === 'reject') return 'error';
    return 'default';
  };

  const getVoteIcon = (vote: string) => {
    if (vote === 'approve') return <CheckCircleOutlined />;
    if (vote === 'reject') return <CloseCircleOutlined />;
    return null;
  };

  if (isFetching) {
    return <Spin size="small" />;
  }

  if (!review) {
    return (
      <Card size="small">
        <Space>
          <Tag color="blue">{signal.pair.toUpperCase()}</Tag>
          <Text type="secondary">Review not available</Text>
        </Space>
      </Card>
    );
  }

  return (
    <Card size="small">
      <Space direction="vertical" style={{ width: '100%' }}>
        <Space style={{ width: '100%', justifyContent: 'space-between' }}>
          <Space>
            <Tag color="blue">{signal.pair.toUpperCase()}</Tag>
            <Badge status={getVoteColor(review.final_vote)} text={review.final_vote.toUpperCase()} />
          </Space>
          <Text type="secondary" style={{ fontSize: 11 }}>
            {(review.confidence_avg * 100).toFixed(0)}% confidence
          </Text>
        </Space>
        {review.consensus_reached && (
          <Tag color="green" style={{ fontSize: 10 }}>CONSENSUS REACHED</Tag>
        )}
        <Descriptions size="small" column={1} items={review.agents.map(agent => ({
          label: getReviewName(agent.agent),
          children: (
            <Space size="small">
              {getVoteIcon(agent.vote)}
              <span>{agent.vote.toUpperCase()}</span>
              <Text type="secondary" style={{ fontSize: 11 }}>
                ({(agent.confidence * 100).toFixed(0)}%)
              </Text>
            </Space>
          ),
        }))} />
      </Space>
    </Card>
  );
}
import { Card, Row, Col, Statistic, Tag, Space, Typography, Alert, Progress, Badge } from 'antd';
import {
  CheckCircleOutlined,
  StopOutlined,
  ThunderboltOutlined,
  ShoppingCartOutlined,
} from '@ant-design/icons';
import { useBotStatus } from '../hooks/useBotStatus';
import { useApi } from '../api/client';

const { Text, Title } = Typography;

export default function Overview() {
  const { data: status } = useBotStatus();
  const { data: signals } = useApi<{ signals: unknown[]; count: number }>('/api/signals');
  const { data: orders } = useApi<{ orders: unknown[]; count: number }>('/api/paper/orders');

  const canTradeLive = status && !status.paper_only && status.live_trading_enabled && !status.kill_switch;
  const riskPct = status?.risk_config
    ? Math.round((parseFloat(status.daily_loss_idr || '0') / parseFloat(status.risk_config.max_daily_loss_idr)) * 100)
    : 0;

  return (
    <div>
      <Title level={4}>System Overview</Title>

      {/* Safety Alert */}
      {status?.paper_only && (
        <Alert
          message="Paper Mode Active — No Real Trades"
          description="The bot is running in paper mode. No real funds are at risk. Configure LIVE_TRADING_ENABLED to enable live trading."
          type="info"
          showIcon
          icon={<CheckCircleOutlined />}
          style={{ marginBottom: 16 }}
        />
      )}

      {status?.kill_switch && (
        <Alert
          message="EMERGENCY STOP ACTIVE"
          description="All trading is halted. Click 'Resume Paper' to reset."
          type="error"
          showIcon
          icon={<StopOutlined />}
          style={{ marginBottom: 16 }}
        />
      )}

      {/* Status Cards */}
      <Row gutter={16} style={{ marginBottom: 24 }}>
        <Col span={6}>
          <Card size="small">
            <Statistic
              title="Execution Mode"
              value={status?.execution_mode ?? 'paper'}
              prefix={<Badge status={status?.kill_switch ? 'error' : 'success'} />}
              valueStyle={{ textTransform: 'capitalize' }}
            />
          </Card>
        </Col>
        <Col span={6}>
          <Card size="small">
            <Statistic
              title="Open Positions"
              value={status?.open_positions ?? 0}
              suffix={`/ ${status?.risk_config?.max_open_positions ?? 5}`}
            />
          </Card>
        </Col>
        <Col span={6}>
          <Card size="small">
            <Statistic
              title="Total Unrealized PnL"
              value={formatIDR(status?.total_unrealized_pnl_idr ?? '0')}
              valueStyle={{ color: Number(status?.total_unrealized_pnl_idr) >= 0 ? '#52c41a' : '#ff4d4f' }}
            />
          </Card>
        </Col>
        <Col span={6}>
          <Card size="small">
            <Statistic
              title="Risk Level"
              value={status?.risk_level ?? 'low'}
              valueStyle={{ textTransform: 'capitalize', color: riskColor(status?.risk_level) }}
            />
          </Card>
        </Col>
      </Row>

      {/* Risk Progress */}
      <Row gutter={16} style={{ marginBottom: 24 }}>
        <Col span={12}>
          <Card title="Daily Loss Budget" size="small">
            <Space direction="vertical" style={{ width: '100%' }}>
              <Progress
                percent={Math.min(riskPct, 100)}
                strokeColor={riskPct > 80 ? '#ff4d4f' : riskPct > 50 ? '#faad14' : '#52c41a'}
                format={(_p) => `${formatIDR(status?.daily_loss_idr ?? '0')} / ${formatIDR(status?.risk_config?.max_daily_loss_idr ?? '200000')}`}
              />
              <Text type="secondary" style={{ fontSize: 12 }}>
                {status?.daily_order_count ?? 0} / {status?.risk_config?.max_daily_orders ?? 20} orders today
              </Text>
            </Space>
          </Card>
        </Col>
        <Col span={12}>
          <Card title="Safety Gates" size="small">
            <Space direction="vertical" style={{ width: '100%' }}>
              <SafetyRow label="Risk Engine" healthy={status?.risk_engine_healthy ?? true} />
              <SafetyRow label="Kill Switch" healthy={!status?.kill_switch} />
              <SafetyRow label="Paper Only" healthy={status?.paper_only ?? true} />
              <SafetyRow label="Live Trading" healthy={!canTradeLive} danger={canTradeLive} />
            </Space>
          </Card>
        </Col>
      </Row>

      {/* Recent Activity */}
      <Row gutter={16}>
        <Col span={12}>
          <Card
            title={<Space><ThunderboltOutlined /> Recent Signals</Space>}
            size="small"
            extra={<a href="/signals">View all</a>}
          >
            <Text type="secondary">{signals?.count ?? 0} signals generated</Text>
          </Card>
        </Col>
        <Col span={12}>
          <Card
            title={<Space><ShoppingCartOutlined /> Paper Orders</Space>}
            size="small"
            extra={<a href="/paper-orders">View all</a>}
          >
            <Text type="secondary">{orders?.count ?? 0} orders placed</Text>
          </Card>
        </Col>
      </Row>
    </div>
  );
}

function SafetyRow({ label, healthy, danger }: { label: string; healthy: boolean; danger?: boolean }) {
  return (
    <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 13 }}>
      <Text>{label}</Text>
      <Tag color={danger ? 'red' : healthy ? 'green' : 'default'}>
        {danger ? '⚠ ENABLED' : healthy ? 'OK' : 'OFF'}
      </Tag>
    </div>
  );
}

function formatIDR(value: string | number): string {
  const num = typeof value === 'string' ? parseFloat(value) : value;
  if (isNaN(num)) return 'Rp 0';
  return new Intl.NumberFormat('id-ID', {
    style: 'currency', currency: 'IDR', minimumFractionDigits: 0,
  }).format(num);
}

function riskColor(level?: string): string {
  const map: Record<string, string> = { low: '#52c41a', medium: '#faad14', high: '#fa541c', critical: '#cf1322' };
  return map[level ?? 'low'] ?? '#52c41a';
}
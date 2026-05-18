import { Layout as AntLayout, Menu, Typography, Tag, Button, Space, Tooltip, message } from 'antd';
import {
  DashboardOutlined,
  LineChartOutlined,
  ThunderboltOutlined,
  ShoppingCartOutlined,
  RobotOutlined,
  SafetyOutlined,
  BookOutlined,
  FileTextOutlined,
  WarningOutlined,
} from '@ant-design/icons';
import { useNavigate, useLocation } from 'react-router-dom';
import { useBotStatus } from '../hooks/useBotStatus';
import { useMutate } from '../api/client';

const { Header, Sider, Content } = AntLayout;
const { Text } = Typography;

export default function Layout({ children }: { children: React.ReactNode }) {
  const navigate = useNavigate();
  const location = useLocation();
  const { data: status, refetch } = useBotStatus();

  const emergencyStopMutation = useMutate<{ status: string; message: string }, null>(
    '/bot/emergency-stop',
    'post',
  );

  const handleEmergencyStop = async () => {
    try {
      await emergencyStopMutation.mutateAsync(null);
      message.success('Emergency stop activated. All trading halted.');
      refetch();
    } catch {
      message.error('Failed to trigger emergency stop');
    }
  };

  const modeBadge = () => {
    if (status?.kill_switch) {
      return <span className="mode-badge emergency">⚠ EMERGENCY STOP</span>;
    }
    if (status?.live_trading_enabled && !status.paper_only) {
      return <span className="mode-badge live">🔴 LIVE</span>;
    }
    return <span className="mode-badge paper">📄 PAPER</span>;
  };

  const riskBadge = () => {
    const level = status?.risk_level || 'low';
    const colors: Record<string, string> = {
      low: 'green', medium: 'gold', high: 'orange', critical: 'red',
    };
    return (
      <Tooltip title={`Risk level: ${level}`}>
        <Tag color={colors[level] || 'default'} style={{ textTransform: 'capitalize' }}>
          {level.toUpperCase()}
        </Tag>
      </Tooltip>
    );
  };

  const menuItems = [
    { key: '/overview', icon: <DashboardOutlined />, label: 'Overview' },
    { key: '/market', icon: <LineChartOutlined />, label: 'Market Watch' },
    { key: '/signals', icon: <ThunderboltOutlined />, label: 'Signals' },
    { key: '/paper-orders', icon: <ShoppingCartOutlined />, label: 'Paper Orders' },
    { key: '/ai-council', icon: <RobotOutlined />, label: 'AI Council' },
    { key: '/risk-config', icon: <SafetyOutlined />, label: 'Risk Config' },
    { key: '/journal', icon: <BookOutlined />, label: 'Journal' },
    { key: '/system-logs', icon: <FileTextOutlined />, label: 'System Logs' },
  ];

  return (
    <AntLayout style={{ minHeight: '100vh' }}>
      <Sider
        breakpoint="lg"
        collapsedWidth="64"
        style={{ background: '#001529', position: 'fixed', height: '100vh', left: 0, top: 0 }}
      >
        <div style={{ padding: '16px', borderBottom: '1px solid #ffffff20' }}>
          <Text strong style={{ color: '#fff', fontSize: 14, display: 'block' }}>
            🤖 Trading Bot
          </Text>
          <Text style={{ color: '#ffffff99', fontSize: 11 }}>Indodax AI v0.1</Text>
        </div>
        <Menu
          theme="dark"
          mode="inline"
          selectedKeys={[location.pathname]}
          items={menuItems}
          onClick={({ key }) => navigate(key)}
          style={{ marginTop: 8 }}
        />
      </Sider>

      <AntLayout style={{ marginLeft: 200 }}>
        {/* Top Status Bar */}
        <Header style={{
          background: '#fff',
          padding: '0 24px',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          borderBottom: '1px solid #f0f0f0',
          position: 'sticky',
          top: 0,
          zIndex: 100,
        }}>
          <Space size="middle">
            {modeBadge()}
            {riskBadge()}
            <span style={{ fontSize: 12, color: '#888' }}>
              {status?.open_positions ?? 0} open positions
            </span>
            <span style={{ fontSize: 12, color: '#888' }}>
              PnL: <strong style={{ color: Number(status?.total_unrealized_pnl_idr) >= 0 ? '#52c41a' : '#ff4d4f' }}>
                {formatIDR(status?.total_unrealized_pnl_idr ?? '0')}
              </strong>
            </span>
          </Space>

          <Space>
            {status?.kill_switch ? (
              <Button type="primary" danger icon={<WarningOutlined />} disabled>
                EMERGENCY STOPPED
              </Button>
            ) : (
              <Button
                danger
                icon={<WarningOutlined />}
                onClick={handleEmergencyStop}
              >
                Emergency Stop
              </Button>
            )}
          </Space>
        </Header>

        {/* Page Content */}
        <Content style={{ padding: '24px' }}>
          {children}
        </Content>
      </AntLayout>
    </AntLayout>
  );
}

function formatIDR(value: string | number): string {
  const num = typeof value === 'string' ? parseFloat(value) : value;
  if (isNaN(num)) return 'Rp 0';
  return new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency: 'IDR',
    minimumFractionDigits: 0,
  }).format(num);
}
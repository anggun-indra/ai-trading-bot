import { Card, Table, Tag, Space, Typography, Spin, Alert } from 'antd';
import { useQuery } from '@tanstack/react-query';
import axios from 'axios';
import dayjs from 'dayjs';
import relativeTime from 'dayjs/plugin/relativeTime';

dayjs.extend(relativeTime);

const { Title } = Typography;

interface TradingPair {
  symbol: string;
  base: string;
  quote: string;
}

interface Ticker {
  pair: string;
  last: string;
  bid: string;
  ask: string;
  high: string;
  low: string;
  volume: string;
  timestamp: string; // ISO string from backend
}

interface MarketRow extends TradingPair {
  last?: string;
  bid?: string;
  ask?: string;
  high?: string;
  low?: string;
  volume?: string;
  timestamp?: string;
}

function formatIDR(value: string | number): string {
  const num = typeof value === 'string' ? parseFloat(value) : value;
  if (isNaN(num)) return 'Rp 0';
  return new Intl.NumberFormat('id-ID', {
    style: 'currency', currency: 'IDR', minimumFractionDigits: 0,
  }).format(num);
}

function formatNum(value: string | number, decimals = 2): string {
  const num = typeof value === 'string' ? parseFloat(value) : value;
  if (isNaN(num)) return '-';
  return num.toLocaleString('id-ID', { minimumFractionDigits: decimals, maximumFractionDigits: decimals });
}

function calcSpread(bid: string | undefined, ask: string | undefined): string {
  if (!bid || !ask) return '-';
  const b = parseFloat(bid);
  const a = parseFloat(ask);
  if (isNaN(b) || isNaN(a) || a === 0) return '-';
  return ((a - b) / a * 10000).toFixed(1) + ' bps';
}

export default function MarketWatch() {
  const { data: pairs, isLoading: pairsLoading, error: pairsError } = useQuery<TradingPair[]>({
    queryKey: ['market-pairs'],
    queryFn: async () => {
      const res = await axios.get<TradingPair[]>('/api/market/pairs');
      return res.data;
    },
    refetchInterval: 30000,
    retry: 2,
  });

  if (pairsError) {
    return (
      <Alert
        message="Failed to load market pairs"
        description="Could not fetch trading pairs from the API. Make sure the backend is running."
        type="error"
        showIcon
      />
    );
  }

  const pairList = pairs ?? [];

  return (
    <div>
      <Title level={4}>Market Watch</Title>
      <Card size="small" style={{ marginBottom: 16 }}>
        <Space>
          <Tag color="blue">{pairList.length} pairs</Tag>
          <Tag color="green">Auto-refresh 30s</Tag>
        </Space>
      </Card>

      <Table<MarketRow>
        dataSource={pairList}
        rowKey="symbol"
        size="small"
        loading={pairsLoading}
        pagination={{ pageSize: 20, showSizeChanger: true }}
        columns={[
          {
            title: 'Pair',
            dataIndex: 'symbol',
            render: (v: string) => <Tag color="blue">{v.toUpperCase()}</Tag>,
            fixed: 'left',
            width: 120,
          },
          {
            title: 'Last Price',
            dataIndex: 'symbol',
            render: (_: string, row: MarketRow) => <TickerCell {...row} />,
            width: 150,
          },
          {
            title: 'Bid',
            dataIndex: 'bid',
            render: (v: string) => v ? <span style={{ color: '#52c41a' }}>{formatIDR(v)}</span> : '-',
            width: 140,
          },
          {
            title: 'Ask',
            dataIndex: 'ask',
            render: (v: string) => v ? <span style={{ color: '#ff4d4f' }}>{formatIDR(v)}</span> : '-',
            width: 140,
          },
          {
            title: 'Spread',
            render: (_: string, row: MarketRow) => {
              const s = calcSpread(row.bid, row.ask);
              return s === '-' ? '-' : <Tag color={parseFloat(s) > 50 ? 'red' : 'green'}>{s}</Tag>;
            },
            width: 100,
          },
          {
            title: '24h High',
            dataIndex: 'high',
            render: (v: string) => v ? formatIDR(v) : '-',
            width: 140,
          },
          {
            title: '24h Low',
            dataIndex: 'low',
            render: (v: string) => v ? formatIDR(v) : '-',
            width: 140,
          },
          {
            title: 'Volume',
            dataIndex: 'volume',
            render: (v: string) => v ? formatNum(v, 4) : '-',
            width: 120,
          },
          {
            title: 'Updated',
            dataIndex: 'timestamp',
            render: (v: string) => v ? dayjs(v).fromNow() : '-',
            width: 100,
          },
        ]}
      />
    </div>
  );
}

function TickerCell({ symbol }: { symbol: string }) {
  const { data, isLoading, error } = useQuery<Ticker>({
    queryKey: [`ticker-${symbol}`],
    queryFn: async () => {
      const res = await axios.get<Ticker>(`/api/market/ticker/${symbol}`);
      return res.data;
    },
    refetchInterval: 15000,
    retry: 1,
  });

  if (isLoading) return <Spin size="small" />;
  if (error || !data) return <span style={{ color: '#ff4d4f', fontSize: 11 }}>Error</span>;

  return (
    <span style={{ fontWeight: 600 }}>
      {formatIDR(data.last ?? '0')}
    </span>
  );
}
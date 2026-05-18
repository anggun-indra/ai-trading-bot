import { Button, Card, Table, Tag, Space, Typography, message, Drawer } from 'antd';
import { ThunderboltOutlined, EyeOutlined } from '@ant-design/icons';
import { useState } from 'react';
import { useApi } from '../api/client';
import axios from 'axios';

const { Title } = Typography;

interface Signal {
  id: string;
  pair: string;
  direction: string;
  strength: string;
  entry_price: string;
  stop_loss: string;
  take_profit: string;
  status: string;
  ai_reviewed: boolean;
  ai_vote: string | null;
  ai_confidence: string | null;
  ai_reason: string | null;
  created_at: string;
  expires_at: string;
}

interface SignalResponse {
  signals: Signal[];
  count: number;
}

const STATUS_COLORS: Record<string, string> = {
  generated: 'blue', under_review: 'orange', approved: 'green', rejected: 'red', expired: 'default',
};

const DIRECTION_COLORS: Record<string, string> = {
  long: 'green', short: 'red',
};

export default function Signals() {
  const { data, refetch, isFetching } = useApi<SignalResponse>('/signals');
  const [selected, setSelected] = useState<Signal | null>(null);
  const [reviewingId, setReviewingId] = useState<string | null>(null);

  const handleGenerate = async () => {
    try {
      const res = await fetch('/api/signals/generate', { method: 'POST' });
      const json = await res.json();
      if (json.signal) {
        message.success('Signal generated');
      } else if (json.rejected) {
        message.warning(`Rejected: ${json.violations?.join(', ')}`);
      } else {
        message.info(json.message ?? 'No signal triggered');
      }
      refetch();
    } catch {
      message.error('Failed to generate signal');
    }
  };

  const handleReview = async (signalId: string) => {
    setReviewingId(signalId);
    try {
      await axios.post(`/api/council/review/${signalId}`);
      message.success('AI review completed');
      refetch();
    } catch {
      message.error('Failed to request AI review');
    } finally {
      setReviewingId(null);
    }
  };

  const signals = data?.signals ?? [];

  return (
    <div>
      <Title level={4}>Trading Signals</Title>
      <Card
        size="small"
        extra={
          <Button type="primary" icon={<ThunderboltOutlined />} onClick={handleGenerate}>
            Generate Signal
          </Button>
        }
        style={{ marginBottom: 16 }}
      >
        <Space>
          <Tag color="blue">{signals.length} signals</Tag>
          <Tag color="orange">AI review required</Tag>
        </Space>
      </Card>

      <Table<Signal>
        dataSource={signals}
        rowKey="id"
        loading={isFetching}
        pagination={{ pageSize: 20, showSizeChanger: true }}
        onRow={(record) => ({
          onDoubleClick: () => setSelected(record),
        })}
        rowClassName={() => 'clickable-row'}
        columns={[
          {
            title: 'Pair',
            dataIndex: 'pair',
            render: (v: string) => <Tag color="blue">{v.toUpperCase()}</Tag>,
            width: 100,
          },
          {
            title: 'Direction',
            dataIndex: 'direction',
            render: (v: string) => <Tag color={DIRECTION_COLORS[v] ?? 'default'}>{v.toUpperCase()}</Tag>,
            width: 90,
          },
          {
            title: 'Strength',
            dataIndex: 'strength',
            render: (v: string) => `${(parseFloat(v) * 100).toFixed(1)}%`,
            width: 80,
          },
          {
            title: 'Status',
            dataIndex: 'status',
            render: (v: string) => <Tag color={STATUS_COLORS[v] ?? 'default'}>{v}</Tag>,
            width: 110,
          },
          {
            title: 'Entry Price',
            dataIndex: 'entry_price',
            render: (v: string) => formatIDR(v),
            width: 130,
          },
          {
            title: 'SL / TP',
            render: (_: unknown, r: Signal) => (
              <span style={{ fontSize: 11, color: '#888' }}>
                {formatIDR(r.stop_loss)} / {formatIDR(r.take_profit)}
              </span>
            ),
            width: 180,
          },
          {
            title: 'AI Review',
            render: (_: string, signal: Signal) => {
              if (signal.ai_reviewed) {
                return (
                  <Space size="small">
                    <Tag color={signal.ai_vote === 'approve' ? 'green' : 'red'}>
                      {signal.ai_vote?.toUpperCase()}
                    </Tag>
                    {signal.ai_confidence && (
                      <Tag color="blue">{(parseFloat(signal.ai_confidence) * 100).toFixed(0)}%</Tag>
                    )}
                  </Space>
                );
              }
              return (
                <Button
                  size="small"
                  icon={<ThunderboltOutlined />}
                  onClick={(e) => { e.stopPropagation(); handleReview(signal.id); }}
                  loading={reviewingId === signal.id}
                >
                  Review
                </Button>
              );
            },
            width: 130,
          },
          {
            title: 'Created',
            dataIndex: 'created_at',
            render: (v: string) => new Date(v).toLocaleString('id-ID'),
            width: 160,
          },
          {
            title: '',
            render: (_: string, signal: Signal) => (
              <Button size="small" icon={<EyeOutlined />} onClick={(e) => { e.stopPropagation(); setSelected(signal); }}>
                Detail
              </Button>
            ),
            width: 80,
          },
        ]}
      />

      {/* Signal detail drawer */}
      <Drawer
        title={`Signal Detail — ${selected?.pair?.toUpperCase() ?? ''}`}
        open={!!selected}
        onClose={() => setSelected(null)}
        width={500}
      >
        {selected && (
          <div>
            <pre style={{ fontSize: 12, overflow: 'auto', maxHeight: 500 }}>
              {JSON.stringify(selected, null, 2)}
            </pre>
            {!selected.ai_reviewed && (
              <Button
                type="primary"
                block
                style={{ marginTop: 16 }}
                icon={<ThunderboltOutlined />}
                loading={reviewingId === selected.id}
                onClick={() => handleReview(selected.id)}
              >
                Request AI Council Review
              </Button>
            )}
          </div>
        )}
      </Drawer>
    </div>
  );
}

function formatIDR(value: string | number): string {
  const num = typeof value === 'string' ? parseFloat(value) : value;
  if (isNaN(num)) return '-';
  return new Intl.NumberFormat('id-ID', {
    style: 'currency', currency: 'IDR', minimumFractionDigits: 0,
  }).format(num);
}
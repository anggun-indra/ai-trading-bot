import { Card, Table, Tag, Space, Typography, Select, DatePicker, Button } from 'antd';
import { DownloadOutlined } from '@ant-design/icons';
import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import axios from 'axios';
import dayjs from 'dayjs';

const { Title } = Typography;

interface JournalEntry {
  id: string;
  event_type: string;
  pair: string | null;
  signal_id: string | null;
  order_id: string | null;
  execution_mode: string;
  decision: string;
  reason: string;
  metadata: unknown | null;
  created_at: string;
}

interface JournalResponse {
  entries: JournalEntry[];
  total: number;
}

const DECISION_COLORS: Record<string, string> = {
  PASSED: 'green', REJECTED: 'red', FILLED: 'blue', GENERATED: 'cyan',
  INITIALIZED: 'default', REVIEWED: 'purple', EMERGENCY_STOP: 'red',
  RESUME_PAPER: 'green', APPROVED: 'green', REJECTED_BY_RISK: 'orange',
};

const EVENT_COLORS: Record<string, string> = {
  signal: 'cyan', order: 'blue', rejection: 'red', system: 'default',
};

export default function Journal() {
  const [eventFilter, setEventFilter] = useState<string | undefined>();
  const [decisionFilter, setDecisionFilter] = useState<string | undefined>();
  const [dateRange, setDateRange] = useState<[dayjs.Dayjs, dayjs.Dayjs] | null>(null);

  const buildUrl = () => {
    const params = new URLSearchParams();
    params.set('limit', '200');
    if (eventFilter) params.set('event_type', eventFilter);
    if (decisionFilter) params.set('decision', decisionFilter);
    if (dateRange) {
      params.set('from', dateRange[0].toISOString());
      params.set('to', dateRange[1].toISOString());
    }
    return `/api/journal?${params.toString()}`;
  };

  const { data, isFetching } = useQuery<JournalResponse>({
    queryKey: ['journal', eventFilter, decisionFilter, dateRange],
    queryFn: async () => {
      const res = await axios.get<JournalResponse>(buildUrl());
      return res.data;
    },
    refetchInterval: 15000,
  });

  const entries = data?.entries ?? [];

  const exportCSV = () => {
    const headers = ['Time', 'Event', 'Decision', 'Pair', 'Reason'];
    const rows = entries.map(e => [
      e.created_at, e.event_type, e.decision, e.pair ?? '', e.reason,
    ]);
    const csv = [headers, ...rows].map(r => r.map(v => `"${v}"`).join(',')).join('\n');
    const blob = new Blob([csv], { type: 'text/csv' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `journal_${dayjs().format('YYYY-MM-DD_HHmm')}.csv`;
    a.click();
    URL.revokeObjectURL(url);
  };

  return (
    <div>
      <Title level={4}>Trading Journal</Title>
      <Card size="small" style={{ marginBottom: 16 }}>
        <Space wrap>
          <Select
            placeholder="Event type"
            allowClear
            style={{ width: 140 }}
            value={eventFilter}
            onChange={v => setEventFilter(v)}
          >
            <Select.Option value="signal">Signal</Select.Option>
            <Select.Option value="order">Order</Select.Option>
            <Select.Option value="rejection">Rejection</Select.Option>
            <Select.Option value="system">System</Select.Option>
          </Select>

          <Select
            placeholder="Decision"
            allowClear
            style={{ width: 160 }}
            value={decisionFilter}
            onChange={v => setDecisionFilter(v)}
          >
            <Select.Option value="GENERATED">Generated</Select.Option>
            <Select.Option value="PASSED">Passed</Select.Option>
            <Select.Option value="REJECTED">Rejected</Select.Option>
            <Select.Option value="FILLED">Filled</Select.Option>
            <Select.Option value="EMERGENCY_STOP">Emergency Stop</Select.Option>
          </Select>

          <DatePicker.RangePicker
            value={dateRange}
            onChange={(d) => setDateRange(d as [dayjs.Dayjs, dayjs.Dayjs] | null)}
            placeholder={['From date', 'To date']}
          />

          <Button icon={<DownloadOutlined />} onClick={exportCSV} disabled={entries.length === 0}>
            Export CSV
          </Button>

          <Tag color="blue">{data?.total ?? entries.length} entries</Tag>
          <Tag color="green">Immutable</Tag>
        </Space>
      </Card>

      <Table<JournalEntry>
        dataSource={entries}
        rowKey="id"
        loading={isFetching}
        pagination={{ pageSize: 50, showSizeChanger: true }}
        scroll={{ x: 900 }}
        columns={[
          {
            title: 'Time',
            dataIndex: 'created_at',
            render: (v: string) => dayjs(v).format('YYYY-MM-DD HH:mm:ss'),
            width: 160,
          },
          {
            title: 'Event',
            dataIndex: 'event_type',
            render: (v: string) => <Tag color={EVENT_COLORS[v] ?? 'default'}>{v}</Tag>,
            width: 100,
          },
          {
            title: 'Decision',
            dataIndex: 'decision',
            render: (v: string) => <Tag color={DECISION_COLORS[v] ?? 'default'}>{v}</Tag>,
            width: 140,
          },
          {
            title: 'Pair',
            dataIndex: 'pair',
            render: (v: string | null) => v ? <Tag color="blue">{v.toUpperCase()}</Tag> : '-',
            width: 100,
          },
          {
            title: 'Reason',
            dataIndex: 'reason',
            ellipsis: true,
          },
          {
            title: 'Mode',
            dataIndex: 'execution_mode',
            render: (v: string) => v.toLowerCase(),
            width: 80,
          },
        ]}
      />
    </div>
  );
}
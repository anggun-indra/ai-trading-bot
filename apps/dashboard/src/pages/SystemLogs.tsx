import { Card, Typography, Tag, Space, Table, Select, Badge } from 'antd';
import { FileTextOutlined, ReloadOutlined } from '@ant-design/icons';
import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import axios from 'axios';
import dayjs from 'dayjs';

const { Title } = Typography;

interface LogEntry {
  timestamp: string;
  level: string;
  message: string;
  target: string;
}

interface LogsResponse {
  logs: LogEntry[];
  count: number;
}

const LEVEL_BADGE: Record<string, 'processing' | 'warning' | 'error' | 'default'> = {
  info: 'processing', warn: 'warning', error: 'error', debug: 'default', trace: 'default',
};

export default function SystemLogs() {
  const [levelFilter, setLevelFilter] = useState<string | undefined>();

  const { data, isFetching, data: logsData } = useQuery<LogsResponse>({
    queryKey: ['logs', levelFilter],
    queryFn: async () => {
      const params = new URLSearchParams();
      params.set('limit', '100');
      if (levelFilter) params.set('level', levelFilter);
      const res = await axios.get<LogsResponse>(`/api/logs?${params.toString()}`);
      return res.data;
    },
    refetchInterval: 5000,
    retry: 2,
  });

  const entries = data?.logs ?? [];

  return (
    <div>
      <Title level={4}>System Logs</Title>
      <Card
        size="small"
        extra={
          <Space>
            <Tag color="blue">{logsData?.count ?? 0} entries</Tag>
            <Tag color="green">Auto-refresh 5s</Tag>
          </Space>
        }
        style={{ marginBottom: 16 }}
      >
        <Space>
          <Select
            placeholder="Log level"
            allowClear
            style={{ width: 120 }}
            value={levelFilter}
            onChange={v => setLevelFilter(v)}
          >
            <Select.Option value="info">Info</Select.Option>
            <Select.Option value="warn">Warn</Select.Option>
            <Select.Option value="error">Error</Select.Option>
            <Select.Option value="debug">Debug</Select.Option>
          </Select>
          <Tag icon={<ReloadOutlined />}>Polling</Tag>
        </Space>
      </Card>

      {entries.length === 0 && !isFetching ? (
        <Card>
          <Space direction="vertical" style={{ width: '100%', textAlign: 'center' }}>
            <FileTextOutlined style={{ fontSize: 48, color: '#ccc' }} />
            <p>No log entries yet. Interact with the bot to generate logs.</p>
            <p style={{ fontSize: 12, color: '#888' }}>
              Tip: Generate signals, create orders, or trigger emergency stop to see log entries.
            </p>
          </Space>
        </Card>
      ) : (
        <Table<LogEntry>
          dataSource={entries}
          rowKey={(_, i) => String(i)}
          loading={isFetching}
          pagination={{ pageSize: 50, showSizeChanger: true }}
          scroll={{ x: 700 }}
          columns={[
            {
              title: 'Time',
              dataIndex: 'timestamp',
              render: (v: string) => dayjs(v).format('YYYY-MM-DD HH:mm:ss'),
              width: 160,
            },
            {
              title: 'Level',
              dataIndex: 'level',
              render: (v: string) => (
                <Badge status={LEVEL_BADGE[v.toLowerCase()] ?? 'default'} text={v.toUpperCase()} />
              ),
              width: 90,
            },
            {
              title: 'Target',
              dataIndex: 'target',
              render: (v: string) => <Tag color="cyan">{v}</Tag>,
              width: 140,
            },
            {
              title: 'Message',
              dataIndex: 'message',
              render: (v: string) => (
                <span style={{ fontFamily: 'monospace', fontSize: 12 }}>{v}</span>
              ),
              ellipsis: true,
            },
          ]}
        />
      )}
    </div>
  );
}
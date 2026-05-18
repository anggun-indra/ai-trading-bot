import { Button, Card, Table, Tag, Space, Typography, Modal, Form, InputNumber, Select, message } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useState } from 'react';
import { useApi, useMutate } from '../api/client';

const { Title } = Typography;

interface Order {
  id: string;
  pair: string;
  side: string;
  quantity: string;
  filled_quantity: string;
  price: string | null;
  status: string;
  execution_mode: string;
  created_at: string;
}

export default function PaperOrders() {
  const { data, isFetching, refetch } = useApi<{ orders: Order[]; count: number }>('/paper/orders');
  const [open, setOpen] = useState(false);
  const [form] = Form.useForm();

  const createOrder = useMutate<{ order: Order }, OrderPayload>('/paper/orders', 'post');
  const cancelOrder = useMutate<{ order_id: string; status: string }, string>('/paper/orders', 'delete');

  const handleCreate = async (values: OrderPayload) => {
    try {
      await createOrder.mutateAsync(values);
      message.success('Paper order placed');
      setOpen(false);
      form.resetFields();
      refetch();
    } catch (e) {
      message.error('Failed to place paper order');
    }
  };

  const handleCancel = async (orderId: string) => {
    try {
      await cancelOrder.mutateAsync(orderId);
      message.success('Order cancelled');
      refetch();
    } catch {
      message.error('Failed to cancel order');
    }
  };

  const orders = data?.orders ?? [];

  return (
    <div>
      <Title level={4}>Paper Orders</Title>
      <Card
        size="small"
        extra={
          <Button type="primary" icon={<PlusOutlined />} onClick={() => setOpen(true)}>
            New Paper Order
          </Button>
        }
        style={{ marginBottom: 16 }}
      >
        <Space>
          <Tag color="blue">{orders.length} orders</Tag>
          <Tag color="green">Paper Mode</Tag>
        </Space>
      </Card>

      <Table
        dataSource={orders}
        rowKey="id"
        loading={isFetching}
        pagination={{ pageSize: 20 }}
        columns={[
          {
            title: 'Pair',
            dataIndex: 'pair',
            render: (v: string) => <Tag color="blue">{v.toUpperCase()}</Tag>,
          },
          {
            title: 'Side',
            dataIndex: 'side',
            render: (v: string) => <Tag color={v === 'buy' ? 'green' : 'red'}>{v.toUpperCase()}</Tag>,
          },
          {
            title: 'Qty',
            dataIndex: 'quantity',
            render: (v: string) => formatQty(v),
          },
          {
            title: 'Filled',
            dataIndex: 'filled_quantity',
            render: (v: string) => formatQty(v),
          },
          {
            title: 'Price',
            dataIndex: 'price',
            render: (v: string | null) => v ? formatIDR(v) : 'Market',
          },
          {
            title: 'Status',
            dataIndex: 'status',
            render: (v: string) => {
              const colors: Record<string, string> = {
                filled: 'green', pending: 'orange', cancelled: 'default', rejected: 'red', failed: 'red',
              };
              return <Tag color={colors[v] ?? 'default'}>{v}</Tag>;
            },
          },
          {
            title: 'Created',
            dataIndex: 'created_at',
            render: (v: string) => new Date(v).toLocaleString('id-ID'),
            width: 160,
          },
          {
            title: 'Action',
            dataIndex: 'id',
            render: (id: string, order: Order) =>
              order.status === 'pending'
                ? <Button size="small" danger onClick={() => handleCancel(id)}>
                    Cancel
                  </Button>
                : '-',
            width: 80,
          },
        ]}
      />

      <Modal
        title="New Paper Order"
        open={open}
        onCancel={() => { setOpen(false); form.resetFields(); }}
        footer={null}
        destroyOnClose
      >
        <Form form={form} layout="vertical" onFinish={handleCreate} initialValues={{ side: 'buy', quantity: 0 }}>
          <Form.Item
            name="pair"
            label="Trading Pair"
            rules={[{ required: true, message: 'Select a trading pair' }]}
          >
            <Select placeholder="Select pair">
              {['btc_idr', 'eth_idr', 'xrp_idr', 'doge_idr', 'sol_idr', 'usdt_idr', 'bnb_idr', 'ada_idr'].map(p => (
                <Select.Option key={p} value={p}>{p.toUpperCase()}</Select.Option>
              ))}
            </Select>
          </Form.Item>

          <Form.Item
            name="side"
            label="Side"
            rules={[{ required: true, message: 'Select side' }]}
          >
            <Select>
              <Select.Option value="buy">Buy</Select.Option>
              <Select.Option value="sell">Sell</Select.Option>
            </Select>
          </Form.Item>

          <Form.Item
            name="quantity"
            label="Quantity"
            rules={[
              { required: true, message: 'Enter quantity' },
              { type: 'number', min: 0.00000001, message: 'Must be greater than 0' },
            ]}
          >
            <InputNumber
              style={{ width: '100%' }}
              placeholder="0.00000000"
              step={0.00000001}
              min={0.00000001}
              stringMode
            />
          </Form.Item>

          <Form.Item
            name="price"
            label="Limit Price (optional — market order if empty)"
          >
            <InputNumber
              style={{ width: '100%' }}
              placeholder="Market if empty"
              min={1}
              prefix="Rp"
              stringMode
            />
          </Form.Item>

          <Form.Item style={{ marginBottom: 0 }}>
            <Button
              type="primary"
              htmlType="submit"
              block
              loading={createOrder.isPending}
            >
              Place Paper Order
            </Button>
          </Form.Item>
        </Form>
      </Modal>
    </div>
  );
}

interface OrderPayload {
  pair: string;
  side: string;
  quantity: string;
  price?: string;
}

function formatIDR(value: string | number): string {
  const num = typeof value === 'string' ? parseFloat(value) : value;
  if (isNaN(num)) return 'Rp 0';
  return new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', minimumFractionDigits: 0 }).format(num);
}

function formatQty(v: string): string {
  const n = parseFloat(v);
  if (isNaN(n)) return '-';
  return n.toFixed(8).replace(/\.?0+$/, '');
}
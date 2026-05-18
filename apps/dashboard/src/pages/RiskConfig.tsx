import { Card, InputNumber, Switch, Button, Space, Typography, Tag, message, Form, Row, Col, Modal, Popconfirm } from 'antd';
import { SafetyOutlined, SaveOutlined, ReloadOutlined } from '@ant-design/icons';
import { useState } from 'react';
import { useApi, useMutate } from '../api/client';

const { Title } = Typography;

interface RiskConfigData {
  max_risk_per_trade_idr: string;
  max_daily_loss_idr: string;
  max_daily_orders: number;
  max_open_positions: number;
  max_allocation_per_asset_idr: string;
  min_liquidity_idr: string;
  max_spread_bps: number;
  stop_loss_required: boolean;
  take_profit_required: boolean;
  allowed_pairs: string[];
}

export default function RiskConfig() {
  const { data: cfg, refetch } = useApi<RiskConfigData>('/risk/config');
  const [form] = Form.useForm();
  const [confirmOpen, setConfirmOpen] = useState(false);

  const saveMutation = useMutate<{ message: string }, RiskConfigPayload>(
    '/risk/config',
    'put',
  );

  const handleSave = async (values: RiskConfigPayload) => {
    setConfirmOpen(true);
    // Store values for confirmation
    form.setFieldsValue(values);
  };

  const handleConfirm = async () => {
    try {
      const values = form.getFieldsValue();
      await saveMutation.mutateAsync(values);
      message.success('Risk config updated successfully');
      setConfirmOpen(false);
      refetch();
    } catch {
      message.error('Failed to update risk config');
    }
  };

  const currentCfg = cfg ?? {
    max_risk_per_trade_idr: '50000',
    max_daily_loss_idr: '200000',
    max_daily_orders: 20,
    max_open_positions: 5,
    max_allocation_per_asset_idr: '500000',
    min_liquidity_idr: '10000000',
    max_spread_bps: 50,
    stop_loss_required: true,
    take_profit_required: true,
    allowed_pairs: [],
  };

  const fields: FieldDef[] = [
    { name: 'max_risk_per_trade_idr', label: 'Max Risk per Trade', suffix: 'IDR', min: 1000, max: 50000000, step: 1000, parseAsString: true },
    { name: 'max_daily_loss_idr', label: 'Max Daily Loss', suffix: 'IDR', min: 1000, max: 100000000, step: 10000, parseAsString: true },
    { name: 'max_daily_orders', label: 'Max Daily Orders', suffix: 'orders', min: 1, max: 200 },
    { name: 'max_open_positions', label: 'Max Open Positions', suffix: 'positions', min: 1, max: 20 },
    { name: 'max_allocation_per_asset_idr', label: 'Max Allocation per Asset', suffix: 'IDR', min: 10000, max: 100000000, step: 10000, parseAsString: true },
    { name: 'min_liquidity_idr', label: 'Min Liquidity', suffix: 'IDR', min: 100000, max: 1000000000, step: 100000, parseAsString: true },
    { name: 'max_spread_bps', label: 'Max Spread', suffix: 'bps', min: 5, max: 500 },
  ];

  return (
    <div>
      <Title level={4}>Risk Configuration</Title>

      {/* Current values display */}
      <Card title={<Space><SafetyOutlined /> Current Risk Parameters</Space>} style={{ marginBottom: 24 }}>
        <Row gutter={[16, 8]}>
          {fields.map(f => (
            <Col span={12} key={f.name}>
              <Space style={{ width: '100%', justifyContent: 'space-between' }}>
                <span style={{ minWidth: 200 }}>{f.label} ({f.suffix})</span>
                <Tag color="blue">{formatField(f.name, currentCfg)}</Tag>
              </Space>
            </Col>
          ))}
          <Col span={12}>
            <Space style={{ width: '100%', justifyContent: 'space-between' }}>
              <span>Stop Loss Required</span>
              <Tag color={currentCfg.stop_loss_required ? 'green' : 'red'}>
                {currentCfg.stop_loss_required ? 'YES' : 'NO'}
              </Tag>
            </Space>
          </Col>
          <Col span={12}>
            <Space style={{ width: '100%', justifyContent: 'space-between' }}>
              <span>Take Profit Required</span>
              <Tag color={currentCfg.take_profit_required ? 'green' : 'red'}>
                {currentCfg.take_profit_required ? 'YES' : 'NO'}
              </Tag>
            </Space>
          </Col>
        </Row>
      </Card>

      {/* Edit form */}
      <Card title="Update Risk Config">
        <Form
          form={form}
          layout="vertical"
          onFinish={handleSave}
          initialValues={currentCfg}
        >
          <Row gutter={16}>
            {fields.map(field => (
              <Col span={12} key={field.name}>
                <Form.Item
                  name={field.name}
                  label={field.label}
                  rules={[
                    { required: true, message: `${field.label} is required` },
                    { type: 'number', min: field.min, message: `Minimum ${formatNum(field.min)}` },
                    { type: 'number', max: field.max, message: `Maximum ${formatNum(field.max)}` },
                  ]}
                >
                  {field.parseAsString ? (
                    <InputNumber
                      style={{ width: '100%' }}
                      formatter={v => `${v}`.replace(/\B(?=(\d{3})+(?!\d))/g, ',')}
                      parser={v => v!.replace(/,/g, '') as unknown as number}
                      prefix="Rp"
                      min={field.min}
                      max={field.max}
                      step={field.step}
                    />
                  ) : (
                    <InputNumber
                      style={{ width: '100%' }}
                      min={field.min}
                      max={field.max}
                      step={field.step ?? 1}
                      suffix={field.suffix}
                    />
                  )}
                </Form.Item>
              </Col>
            ))}
          </Row>

          <Row gutter={16}>
            <Col span={12}>
              <Form.Item name="stop_loss_required" valuePropName="checked" label="Safety Requirements">
                <Space direction="vertical">
                  <div>
                    <Switch checkedChildren="ON" unCheckedChildren="OFF" />
                    <span style={{ marginLeft: 8 }}>Stop Loss Required</span>
                  </div>
                  <div>
                    <Form.Item name="take_profit_required" valuePropName="checked" noStyle>
                      <Switch checkedChildren="ON" unCheckedChildren="OFF" />
                    </Form.Item>
                    <span style={{ marginLeft: 8 }}>Take Profit Required</span>
                  </div>
                </Space>
              </Form.Item>
            </Col>
            <Col span={12}>
              <Form.Item name="allowed_pairs" label="Allowed Pairs (leave empty for all)">
                <InputNumber
                  style={{ width: '100%' }}
                  placeholder="Comma-separated pairs. Empty = all allowed."
                  disabled
                  addonAfter="Configure via ALLOWED_PAIRS env var"
                />
              </Form.Item>
            </Col>
          </Row>

          <Space>
            <Popconfirm
              title="Confirm Risk Config Change"
              description="This will affect trading decisions immediately. Continue?"
              onConfirm={handleConfirm}
              onCancel={() => setConfirmOpen(false)}
              open={confirmOpen}
              okText="Yes, apply"
              cancelText="Cancel"
            >
              <Button
                type="primary"
                icon={<SaveOutlined />}
                htmlType="submit"
                loading={saveMutation.isPending}
              >
                Save Configuration
              </Button>
            </Popconfirm>
            <Button
              icon={<ReloadOutlined />}
              onClick={() => { form.setFieldsValue(currentCfg); message.info('Reset to current values'); }}
            >
              Reset
            </Button>
          </Space>
        </Form>
      </Card>

      {/* Confirmation modal */}
      <Modal
        title="⚠️ Confirm Risk Config Change"
        open={confirmOpen}
        onOk={handleConfirm}
        onCancel={() => setConfirmOpen(false)}
        okText="Apply Changes"
        okButtonProps={{ danger: true }}
      >
        <p>This change will affect trading decisions immediately.</p>
        <p>Make sure you understand the impact before applying.</p>
      </Modal>
    </div>
  );
}

interface FieldDef {
  name: string;
  label: string;
  suffix: string;
  min: number;
  max: number;
  step?: number;
  parseAsString?: boolean;
}

interface RiskConfigPayload {
  max_risk_per_trade_idr?: string;
  max_daily_loss_idr?: string;
  max_daily_orders?: number;
  max_open_positions?: number;
  max_allocation_per_asset_idr?: string;
  min_liquidity_idr?: string;
  max_spread_bps?: number;
  stop_loss_required?: boolean;
  take_profit_required?: boolean;
  allowed_pairs?: string[];
}

function formatField(name: string, cfg: RiskConfigData): string {
  const v = (cfg as unknown as Record<string, unknown>)[name];
  if (typeof v === 'string') return 'Rp ' + parseInt(v).toLocaleString('id-ID');
  if (typeof v === 'number') return v.toLocaleString('id-ID');
  return String(v ?? 'N/A');
}

function formatNum(n: number): string {
  return n.toLocaleString('id-ID');
}
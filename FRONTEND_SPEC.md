# Frontend Specification

## Stack

- React
- TypeScript
- Vite
- Ant Design
- TanStack Query
- React Router
- Zustand or Redux Toolkit
- Recharts or ECharts

## Layout

Use enterprise dashboard layout:

- left sidebar navigation
- top bar with bot status
- main content area
- responsive layout for smaller screens

## Global Status Bar

Always show:

- mode: paper / semi-auto / live
- kill switch status
- database status
- redis status
- exchange status
- latest worker heartbeat
- emergency stop button

## Pages

### Overview

Cards:

- Bot Mode
- Daily PnL
- Open Positions
- Signals Today
- Orders Today
- Daily Loss Limit Usage
- AI Council Status
- Risk Engine Status

Tables:

- Latest Signals
- Latest Journal Events

### Market Watch

Show:

- pair
- last price
- bid
- ask
- spread
- volume
- timestamp

### Signals

Show:

- pair
- strategy
- side
- confidence
- status
- entry
- stop loss
- take profit
- created time
- action: view detail / create paper order

### Paper Orders

Show:

- pair
- side
- price
- quantity
- notional
- status
- linked signal
- created time

### AI Council

Show:

- signal
- agent name
- vote
- confidence
- reason
- warnings

### Risk Config

Form fields:

- allowed pairs
- max risk per trade
- max daily loss
- max open positions
- max daily orders
- max position size IDR
- min order size IDR
- max spread
- require stop loss
- require take profit

Use confirmation modal before saving.

### Journal

Show audit trail:

- timestamp
- severity
- event type
- message
- entity type
- details drawer

### System Logs

MVP can show journal events first.

## UX Requirements

- Paper mode must be visually obvious.
- Live mode must be visually dangerous and require confirmation.
- Emergency stop button must be visible.
- Dangerous actions require modal confirmation.
- Empty states must be friendly and informative.
- Tables must support pagination.
- Use consistent date/time formatting.

## Ant Design Components

Use:

- Layout
- Menu
- Card
- Statistic
- Table
- Tag
- Button
- Modal
- Drawer
- Form
- InputNumber
- Select
- Alert
- Badge
- Timeline
- Descriptions
- Space


import { lazy, Suspense } from 'react';
import { Routes, Route, Navigate } from 'react-router-dom';
import { Spin } from 'antd';
import Layout from './components/Layout';

// Code-split pages — each route loads only when navigated to.
// Bundle drops from ~1.3MB to ~150-300KB per route.
const Overview     = lazy(() => import('./pages/Overview'));
const MarketWatch  = lazy(() => import('./pages/MarketWatch'));
const Signals      = lazy(() => import('./pages/Signals'));
const PaperOrders  = lazy(() => import('./pages/PaperOrders'));
const AICouncil    = lazy(() => import('./pages/AICouncil'));
const RiskConfig   = lazy(() => import('./pages/RiskConfig'));
const Journal      = lazy(() => import('./pages/Journal'));
const SystemLogs   = lazy(() => import('./pages/SystemLogs'));

/// Fallback shown while the page chunk is loading.
function PageFallback() {
  return (
    <div style={{ display: 'flex', justifyContent: 'center', alignItems: 'center', height: '100%' }}>
      <Spin size="large" tip="Loading..." />
    </div>
  );
}

export default function App() {
  return (
    <Layout>
      <Suspense fallback={<PageFallback />}>
        <Routes>
          <Route path="/" element={<Navigate to="/overview" replace />} />
          <Route path="/overview" element={<Overview />} />
          <Route path="/market" element={<MarketWatch />} />
          <Route path="/signals" element={<Signals />} />
          <Route path="/paper-orders" element={<PaperOrders />} />
          <Route path="/ai-council" element={<AICouncil />} />
          <Route path="/risk-config" element={<RiskConfig />} />
          <Route path="/journal" element={<Journal />} />
          <Route path="/system-logs" element={<SystemLogs />} />
        </Routes>
      </Suspense>
    </Layout>
  );
}

import { Routes, Route, Navigate } from 'react-router-dom';
import Layout from './components/Layout';
import Overview from './pages/Overview';
import MarketWatch from './pages/MarketWatch';
import Signals from './pages/Signals';
import PaperOrders from './pages/PaperOrders';
import AICouncil from './pages/AICouncil';
import RiskConfig from './pages/RiskConfig';
import Journal from './pages/Journal';
import SystemLogs from './pages/SystemLogs';

export default function App() {
  return (
    <Layout>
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
    </Layout>
  );
}
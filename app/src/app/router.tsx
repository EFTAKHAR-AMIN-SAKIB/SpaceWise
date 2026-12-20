import { Navigate, Route, Routes } from 'react-router-dom';
import { Layout } from '@/app/Layout';
import { AiTools } from '@/pages/AiTools';
import { Apps } from '@/pages/Apps';
import { Categories } from '@/pages/Categories';
import { Dashboard } from '@/pages/Dashboard';
import { DevProjects } from '@/pages/DevProjects';
import { Duplicates } from '@/pages/Duplicates';
import { Explorer } from '@/pages/Explorer';
import { History } from '@/pages/History';
import { LargeOld } from '@/pages/LargeOld';
import { Settings } from '@/pages/Settings';
import { SmartClean } from '@/pages/SmartClean';

export function AppRouter() {
  return (
    <Layout>
      <Routes>
        <Route path="/" element={<Dashboard />} />
        <Route path="/smart-clean" element={<SmartClean />} />
        <Route path="/categories" element={<Categories />} />
        <Route path="/dev-projects" element={<DevProjects />} />
        <Route path="/ai-tools" element={<AiTools />} />
        <Route path="/explorer" element={<Explorer />} />
        <Route path="/large-old" element={<LargeOld />} />
        <Route path="/duplicates" element={<Duplicates />} />
        <Route path="/apps" element={<Apps />} />
        <Route path="/history" element={<History />} />
        <Route path="/settings" element={<Settings />} />
        <Route path="*" element={<Navigate to="/" replace />} />
      </Routes>
    </Layout>
  );
}

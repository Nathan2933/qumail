import { useEffect } from 'react'
import { useNavigate } from 'react-router-dom'
import { Shield, Lock, Clock, Activity } from 'lucide-react'
import SecurityMonitor from '../components/SecurityMonitor'
import QuantumThreatDashboard from '../components/QuantumThreatDashboard'
import BrandNav from '../components/BrandNav'

export default function Dashboard() {
  const navigate = useNavigate()
  useEffect(() => {
    if (!localStorage.getItem('token')) navigate('/login', { replace: true })
  }, [navigate])

  return (
    <div className="min-h-screen flex flex-col bg-canvas">
      <BrandNav variant="app" />

      <main className="flex-1 container mx-auto px-4 py-8 max-w-7xl w-full">
        <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6 sm:p-8 mb-8">
          <h2 className="text-2xl sm:text-3xl font-bold text-gray-900">Welcome to QuMail</h2>
          <p className="text-gray-600 mt-2 max-w-2xl">
            Quantum-safe messaging with ML-KEM and ML-DSA — overview and live security posture.
          </p>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-4 gap-4 mb-8">
          <StatCard
            icon={<Lock className="h-6 w-6 text-black" strokeWidth={2} />}
            title="Messages sent"
            value="0"
            subtitle="Quantum-safe pipeline"
          />
          <StatCard
            icon={<Clock className="h-6 w-6 text-black" strokeWidth={2} />}
            title="Time-locked"
            value="0"
            subtitle="Pending unlock"
          />
          <StatCard
            icon={<Shield className="h-6 w-6 text-black" strokeWidth={2} />}
            title="Hybrid mode"
            value="Active"
            subtitle="PQC + classical"
          />
          <StatCard
            icon={<Activity className="h-6 w-6 text-black" strokeWidth={2} />}
            title="Security status"
            value="Healthy"
            subtitle="Systems operational"
          />
        </div>

        <div className="mb-8">
          <SecurityMonitor />
        </div>
        <QuantumThreatDashboard />
      </main>
    </div>
  )
}

function StatCard({
  icon,
  title,
  value,
  subtitle,
}: {
  icon: React.ReactNode
  title: string
  value: string
  subtitle: string
}) {
  return (
    <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6">
      <div className="flex items-start justify-between mb-4">{icon}</div>
      <h3 className="text-sm font-medium text-gray-500 mb-1">{title}</h3>
      <p className="text-2xl font-bold text-gray-900 mb-1">{value}</p>
      <p className="text-xs text-gray-500">{subtitle}</p>
    </div>
  )
}

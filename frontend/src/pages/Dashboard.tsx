import { Shield, Lock, Clock, Activity } from 'lucide-react'
import SecurityMonitor from '../components/SecurityMonitor'
import QuantumThreatDashboard from '../components/QuantumThreatDashboard'

export default function Dashboard() {
  return (
    <div className="min-h-screen text-white">
      {/* Header */}
      <header className="border-b border-quantum-700/30 bg-gray-900/50 backdrop-blur-sm">
        <div className="container mx-auto px-4 py-4">
          <div className="flex items-center justify-between">
            <div className="flex items-center space-x-3">
              <Shield className="h-8 w-8 text-quantum-400" />
              <h1 className="text-2xl font-bold">QuMail</h1>
              <span className="px-2 py-1 text-xs bg-quantum-500/20 text-quantum-300 rounded-full">
                Quantum-Safe
              </span>
            </div>
            <nav className="flex space-x-6">
              <a href="/" className="hover:text-quantum-400 transition">Dashboard</a>
              <a href="/messages" className="hover:text-quantum-400 transition">Messages</a>
              <a href="/security" className="hover:text-quantum-400 transition">Security</a>
            </nav>
          </div>
        </div>
      </header>

      <main className="container mx-auto px-4 py-8">
        {/* Welcome Section */}
        <div className="mb-8">
          <h2 className="text-3xl font-bold mb-2">Welcome to QuMail</h2>
          <p className="text-gray-400">
            Industry-first quantum-safe messaging platform with ML-KEM and ML-DSA
          </p>
        </div>

        {/* Quick Stats */}
        <div className="grid grid-cols-1 md:grid-cols-4 gap-6 mb-8">
          <StatCard
            icon={<Lock className="h-6 w-6" />}
            title="Messages Sent"
            value="0"
            subtitle="All quantum-safe"
            color="blue"
          />
          <StatCard
            icon={<Clock className="h-6 w-6" />}
            title="Time-Locked"
            value="0"
            subtitle="Pending unlock"
            color="purple"
          />
          <StatCard
            icon={<Shield className="h-6 w-6" />}
            title="Hybrid Mode"
            value="Active"
            subtitle="PQC + Classical"
            color="green"
          />
          <StatCard
            icon={<Activity className="h-6 w-6" />}
            title="Security Status"
            value="Healthy"
            subtitle="All systems operational"
            color="green"
          />
        </div>

        {/* Security Monitor */}
        <div className="mb-8">
          <SecurityMonitor />
        </div>

        {/* Quantum Threat Dashboard */}
        <div>
          <QuantumThreatDashboard />
        </div>
      </main>
    </div>
  )
}

interface StatCardProps {
  icon: React.ReactNode
  title: string
  value: string
  subtitle: string
  color: 'blue' | 'purple' | 'green'
}

function StatCard({ icon, title, value, subtitle, color }: StatCardProps) {
  const colorClasses = {
    blue: 'from-quantum-600 to-quantum-800',
    purple: 'from-purple-600 to-purple-800',
    green: 'from-green-600 to-green-800',
  }

  return (
    <div className={`bg-gradient-to-br ${colorClasses[color]} rounded-lg p-6 shadow-lg`}>
      <div className="flex items-center justify-between mb-4">
        <div className="text-white/80">{icon}</div>
      </div>
      <h3 className="text-sm font-medium text-white/80 mb-1">{title}</h3>
      <p className="text-2xl font-bold mb-1">{value}</p>
      <p className="text-xs text-white/60">{subtitle}</p>
    </div>
  )
}









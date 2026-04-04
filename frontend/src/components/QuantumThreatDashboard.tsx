import { TrendingUp, Cpu, AlertTriangle, Info } from 'lucide-react'
import {
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
  Area,
  AreaChart,
} from 'recharts'

const quantumProgressData = [
  { year: '2020', qubits: 53, threat: 5 },
  { year: '2021', qubits: 127, threat: 8 },
  { year: '2022', qubits: 433, threat: 12 },
  { year: '2023', qubits: 1121, threat: 18 },
  { year: '2024', qubits: 1800, threat: 25 },
  { year: '2025', qubits: 2500, threat: 32 },
]

const currentThreatLevel = {
  level: 'LOW',
  percentage: 25,
  estimatedYearsUntilThreat: 15,
}

export default function QuantumThreatDashboard() {
  return (
    <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6 sm:p-8">
      <div className="flex items-center justify-between mb-6 flex-wrap gap-4">
        <h3 className="text-xl font-semibold text-gray-900 flex items-center gap-2">
          <Cpu className="h-7 w-7 text-black shrink-0" strokeWidth={2} />
          Quantum threat dashboard
        </h3>
        <div className="flex items-center gap-2 text-sm text-gray-600">
          <TrendingUp className="h-4 w-4 text-black" strokeWidth={2} />
          <span>Monitoring (demo data)</span>
        </div>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-4 mb-6">
        <ThreatCard
          title="Current threat level"
          value={currentThreatLevel.level}
          subtitle={`${currentThreatLevel.percentage}% to critical (simulated)`}
          icon={<AlertTriangle className="h-6 w-6 text-black" strokeWidth={2} />}
        />
        <ThreatCard
          title="Estimated safe period"
          value={`${currentThreatLevel.estimatedYearsUntilThreat}+ years`}
          subtitle="Until meaningful quantum threat (illustrative)"
          icon={<Info className="h-6 w-6 text-black" strokeWidth={2} />}
        />
        <ThreatCard
          title="Latest quantum computer"
          value="2,500 qubits"
          subtitle="Illustrative headline (2025)"
          icon={<Cpu className="h-6 w-6 text-black" strokeWidth={2} />}
        />
      </div>

      <div className="bg-gray-50 rounded-xl border border-gray-200 p-4 mb-6">
        <h4 className="font-medium text-gray-900 mb-4">Quantum computing progress</h4>
        <ResponsiveContainer width="100%" height={250}>
          <AreaChart data={quantumProgressData}>
            <defs>
              <linearGradient id="colorQubitsBrand" x1="0" y1="0" x2="0" y2="1">
                <stop offset="5%" stopColor="#3C5A3E" stopOpacity={0.35} />
                <stop offset="95%" stopColor="#3C5A3E" stopOpacity={0} />
              </linearGradient>
            </defs>
            <CartesianGrid strokeDasharray="3 3" stroke="#e5e7eb" />
            <XAxis dataKey="year" stroke="#6b7280" fontSize={12} />
            <YAxis stroke="#6b7280" fontSize={12} />
            <Tooltip
              contentStyle={{
                backgroundColor: '#fff',
                border: '1px solid #e5e7eb',
                borderRadius: '0.5rem',
                color: '#111',
              }}
            />
            <Area
              type="monotone"
              dataKey="qubits"
              stroke="#3C5A3E"
              strokeWidth={2}
              fillOpacity={1}
              fill="url(#colorQubitsBrand)"
            />
          </AreaChart>
        </ResponsiveContainer>
      </div>

      <div className="space-y-3">
        <h4 className="font-medium text-gray-900">Latest news (demo)</h4>
        <NewsItem
          date="Nov 2025"
          title="IBM unveils 2,500-qubit quantum processor"
          impact="LOW"
          description="Still not large enough to threaten current PQC algorithms"
        />
        <NewsItem
          date="Oct 2025"
          title="NIST finalizes PQC standards (FIPS 203, 204, 205)"
          impact="POSITIVE"
          description="Standardization complete, adoption accelerating"
        />
        <NewsItem
          date="Sep 2025"
          title="Google achieves quantum error correction milestone"
          impact="MEDIUM"
          description="Progress toward fault-tolerant quantum computing"
        />
      </div>

      <div className="mt-6 bg-gray-50 border border-gray-200 rounded-xl p-4 flex gap-3">
        <Info className="h-5 w-5 text-black shrink-0 mt-0.5" strokeWidth={2} />
        <div className="text-sm text-gray-700">
          <p className="font-semibold text-gray-900 mb-1">What this means</p>
          <p>
            This view tracks quantum progress estimates. Your messages use post-quantum algorithms designed to remain
            secure against future large-scale quantum computers.
          </p>
        </div>
      </div>
    </div>
  )
}

function ThreatCard({
  title,
  value,
  subtitle,
  icon,
}: {
  title: string
  value: string
  subtitle: string
  icon: React.ReactNode
}) {
  return (
    <div className="bg-gray-50 rounded-xl border border-gray-200 p-4">
      <div className="flex items-center justify-between mb-3">
        <span className="text-sm font-medium text-gray-600">{title}</span>
        <div className="text-black">{icon}</div>
      </div>
      <p className="text-xl font-bold text-gray-900 mb-1">{value}</p>
      <p className="text-xs text-gray-500">{subtitle}</p>
    </div>
  )
}

function NewsItem({
  date,
  title,
  impact,
  description,
}: {
  date: string
  title: string
  impact: 'LOW' | 'MEDIUM' | 'HIGH' | 'POSITIVE'
  description: string
}) {
  const impactStyles = {
    LOW: 'bg-emerald-100 text-emerald-900',
    MEDIUM: 'bg-amber-100 text-amber-900',
    HIGH: 'bg-red-100 text-red-900',
    POSITIVE: 'bg-sky-100 text-sky-900',
  }

  return (
    <div className="bg-gray-50 rounded-xl border border-gray-100 p-4">
      <div className="flex items-center justify-between mb-2">
        <span className="text-xs text-gray-500">{date}</span>
        <span className={`text-xs px-2 py-1 rounded-full font-medium ${impactStyles[impact]}`}>{impact}</span>
      </div>
      <h5 className="font-medium text-gray-900 mb-1">{title}</h5>
      <p className="text-sm text-gray-600">{description}</p>
    </div>
  )
}

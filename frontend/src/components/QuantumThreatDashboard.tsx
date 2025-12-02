import { TrendingUp, Cpu, AlertTriangle, Info } from 'lucide-react'
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, Area, AreaChart } from 'recharts'

// Simulated quantum computing progress data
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
  color: 'green',
}

export default function QuantumThreatDashboard() {
  return (
    <div className="bg-gray-800/30 rounded-lg p-6">
      <div className="flex items-center justify-between mb-6">
        <h3 className="text-xl font-semibold flex items-center">
          <Cpu className="h-6 w-6 mr-2 text-purple-400" />
          Quantum Threat Dashboard
        </h3>
        <div className="flex items-center space-x-2">
          <TrendingUp className="h-4 w-4 text-purple-400" />
          <span className="text-sm text-gray-400">Real-time monitoring</span>
        </div>
      </div>

      {/* Current Threat Level */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mb-6">
        <ThreatCard
          title="Current Threat Level"
          value={currentThreatLevel.level}
          subtitle={`${currentThreatLevel.percentage}% to critical`}
          color="green"
          icon={<AlertTriangle className="h-6 w-6" />}
        />
        <ThreatCard
          title="Estimated Safe Period"
          value={`${currentThreatLevel.estimatedYearsUntilThreat}+ years`}
          subtitle="Until quantum threat"
          color="blue"
          icon={<Info className="h-6 w-6" />}
        />
        <ThreatCard
          title="Latest Quantum Computer"
          value="2,500 qubits"
          subtitle="IBM Quantum System (2025)"
          color="purple"
          icon={<Cpu className="h-6 w-6" />}
        />
      </div>

      {/* Quantum Progress Chart */}
      <div className="bg-gray-900/50 rounded-lg p-4 mb-6">
        <h4 className="font-medium mb-4">Quantum Computing Progress</h4>
        <ResponsiveContainer width="100%" height={250}>
          <AreaChart data={quantumProgressData}>
            <defs>
              <linearGradient id="colorQubits" x1="0" y1="0" x2="0" y2="1">
                <stop offset="5%" stopColor="#a855f7" stopOpacity={0.8}/>
                <stop offset="95%" stopColor="#a855f7" stopOpacity={0}/>
              </linearGradient>
            </defs>
            <CartesianGrid strokeDasharray="3 3" stroke="#374151" />
            <XAxis dataKey="year" stroke="#9ca3af" />
            <YAxis stroke="#9ca3af" />
            <Tooltip
              contentStyle={{
                backgroundColor: '#1f2937',
                border: '1px solid #374151',
                borderRadius: '0.5rem',
              }}
            />
            <Area
              type="monotone"
              dataKey="qubits"
              stroke="#a855f7"
              fillOpacity={1}
              fill="url(#colorQubits)"
            />
          </AreaChart>
        </ResponsiveContainer>
      </div>

      {/* Latest News & Updates */}
      <div className="space-y-3">
        <h4 className="font-medium">Latest Quantum Computing News</h4>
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

      {/* Info Box */}
      <div className="mt-6 bg-blue-500/10 border border-blue-500/30 rounded-lg p-4">
        <div className="flex items-start space-x-3">
          <Info className="h-5 w-5 text-blue-400 mt-0.5 flex-shrink-0" />
          <div className="text-sm">
            <p className="font-medium mb-1">What does this mean?</p>
            <p className="text-gray-300">
              This dashboard tracks the progress of quantum computing technology to estimate when quantum computers
              might become powerful enough to break classical cryptography. Your messages are protected with
              <strong className="text-white"> post-quantum algorithms</strong> that remain secure even against future
              quantum computers.
            </p>
          </div>
        </div>
      </div>
    </div>
  )
}

interface ThreatCardProps {
  title: string
  value: string
  subtitle: string
  color: 'green' | 'blue' | 'purple' | 'yellow' | 'red'
  icon: React.ReactNode
}

function ThreatCard({ title, value, subtitle, color, icon }: ThreatCardProps) {
  const colorClasses = {
    green: 'from-green-600 to-green-800',
    blue: 'from-blue-600 to-blue-800',
    purple: 'from-purple-600 to-purple-800',
    yellow: 'from-yellow-600 to-yellow-800',
    red: 'from-red-600 to-red-800',
  }

  return (
    <div className={`bg-gradient-to-br ${colorClasses[color]} rounded-lg p-4`}>
      <div className="flex items-center justify-between mb-3">
        <span className="text-sm text-white/80">{title}</span>
        <div className="text-white/80">{icon}</div>
      </div>
      <p className="text-2xl font-bold mb-1">{value}</p>
      <p className="text-xs text-white/60">{subtitle}</p>
    </div>
  )
}

interface NewsItemProps {
  date: string
  title: string
  impact: 'LOW' | 'MEDIUM' | 'HIGH' | 'POSITIVE'
  description: string
}

function NewsItem({ date, title, impact, description }: NewsItemProps) {
  const impactColors = {
    LOW: 'bg-green-500/20 text-green-400',
    MEDIUM: 'bg-yellow-500/20 text-yellow-400',
    HIGH: 'bg-red-500/20 text-red-400',
    POSITIVE: 'bg-blue-500/20 text-blue-400',
  }

  return (
    <div className="bg-gray-900/50 rounded-lg p-4">
      <div className="flex items-center justify-between mb-2">
        <span className="text-xs text-gray-400">{date}</span>
        <span className={`text-xs px-2 py-1 rounded-full ${impactColors[impact]}`}>
          {impact}
        </span>
      </div>
      <h5 className="font-medium mb-1">{title}</h5>
      <p className="text-sm text-gray-400">{description}</p>
    </div>
  )
}






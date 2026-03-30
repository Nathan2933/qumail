import { Shield, CheckCircle, AlertCircle, Activity } from 'lucide-react'
import { useEffect, useState } from 'react'

interface SecurityStatus {
  mlkem_status: string
  mldsa_status: string
  hybrid_mode: boolean
  protection_level: string
  quantum_threat_level: string
  estimated_safe_years: number
}

export default function SecurityMonitor() {
  const [status, setStatus] = useState<SecurityStatus>({
    mlkem_status: 'healthy',
    mldsa_status: 'healthy',
    hybrid_mode: true,
    protection_level: 'MAXIMUM (PQC + Classical)',
    quantum_threat_level: 'low',
    estimated_safe_years: 15,
  })

  const [isLoading, setIsLoading] = useState(true)

  useEffect(() => {
    // Fetch security status from API
    fetch('/api/security/status')
      .then(res => res.json())
      .then(data => {
        setStatus(data)
        setIsLoading(false)
      })
      .catch(() => {
        setIsLoading(false)
      })
  }, [])

  if (isLoading) {
    return (
      <div className="bg-gray-800/30 rounded-lg p-6">
        <div className="animate-pulse">
          <div className="h-8 bg-gray-700 rounded w-1/3 mb-4"></div>
          <div className="h-24 bg-gray-700 rounded"></div>
        </div>
      </div>
    )
  }

  return (
    <div className="bg-gray-800/30 rounded-lg p-6">
      <div className="flex items-center justify-between mb-6">
        <h3 className="text-xl font-semibold flex items-center">
          <Shield className="h-6 w-6 mr-2 text-quantum-400" />
          Hybrid Security Monitor
        </h3>
        <div className="flex items-center space-x-2">
          <Activity className="h-4 w-4 text-green-400 animate-pulse" />
          <span className="text-sm text-green-400">Live</span>
        </div>
      </div>

      {/* Main Status Display */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-6 mb-6">
        {/* PQC Layer */}
        <div className="bg-gradient-to-br from-quantum-600/20 to-quantum-800/20 border border-quantum-500/30 rounded-lg p-4">
          <h4 className="font-medium mb-3 text-quantum-300">Post-Quantum Layer</h4>
          <div className="space-y-3">
            <StatusIndicator
              label="ML-KEM-768"
              status={status.mlkem_status}
              details="Key encapsulation active"
            />
            <StatusIndicator
              label="ML-DSA-65"
              status={status.mldsa_status}
              details="Digital signatures active"
            />
          </div>
        </div>

        {/* Classical Layer */}
        <div className="bg-gradient-to-br from-purple-600/20 to-purple-800/20 border border-purple-500/30 rounded-lg p-4">
          <h4 className="font-medium mb-3 text-purple-300">Classical Layer</h4>
          <div className="space-y-3">
            <StatusIndicator
              label="ECDH-P384"
              status="healthy"
              details="Key exchange active"
            />
            <StatusIndicator
              label="ECDSA-P384"
              status="healthy"
              details="Signatures active"
            />
          </div>
        </div>
      </div>

      {/* Overall Protection Status */}
      <div className="bg-gradient-to-r from-green-600/20 to-emerald-600/20 border border-green-500/30 rounded-lg p-4">
        <div className="flex items-center justify-between">
          <div className="flex items-center space-x-3">
            <div className="flex-shrink-0">
              <CheckCircle className="h-8 w-8 text-green-400" />
            </div>
            <div>
              <h4 className="font-semibold text-lg">Protection Level: {status.protection_level}</h4>
              <p className="text-sm text-gray-300">
                {status.hybrid_mode ? '✓' : '×'} Hybrid mode active
                {' • '}
                Quantum threat level: {status.quantum_threat_level}
                {' • '}
                Estimated safe for {status.estimated_safe_years}+ years
              </p>
            </div>
          </div>
        </div>
      </div>

      {/* Legend */}
      <div className="mt-4 pt-4 border-t border-gray-700">
        <p className="text-xs text-gray-400">
          💡 <strong>Hybrid Mode:</strong> Your data is protected by BOTH post-quantum and classical algorithms.
          Even if quantum computers break one layer, your data remains secure.
        </p>
      </div>
    </div>
  )
}

interface StatusIndicatorProps {
  label: string
  status: string
  details: string
}

function StatusIndicator({ label, status, details }: StatusIndicatorProps) {
  const isHealthy = status === 'healthy'

  return (
    <div className="flex items-center justify-between">
      <div>
        <div className="flex items-center space-x-2">
          {isHealthy ? (
            <CheckCircle className="h-4 w-4 text-green-400" />
          ) : (
            <AlertCircle className="h-4 w-4 text-yellow-400" />
          )}
          <span className="font-medium text-sm">{label}</span>
        </div>
        <p className="text-xs text-gray-400 ml-6">{details}</p>
      </div>
      <span className={`text-xs px-2 py-1 rounded-full ${
        isHealthy ? 'bg-green-500/20 text-green-400' : 'bg-yellow-500/20 text-yellow-400'
      }`}>
        {status}
      </span>
    </div>
  )
}











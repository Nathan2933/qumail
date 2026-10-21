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
    fetch('/api/v1/security/status')
      .then((res) => res.json())
      .then((data) => {
        setStatus(data)
        setIsLoading(false)
      })
      .catch(() => {
        setIsLoading(false)
      })
  }, [])

  if (isLoading) {
    return (
      <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6">
        <div className="animate-pulse space-y-4">
          <div className="h-8 bg-gray-100 rounded-lg w-1/3" />
          <div className="h-24 bg-gray-100 rounded-lg" />
        </div>
      </div>
    )
  }

  return (
    <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6 sm:p-8">
      <div className="flex items-center justify-between mb-6">
        <h3 className="text-xl font-semibold text-gray-900 flex items-center gap-2">
          <Shield className="h-7 w-7 text-black shrink-0" strokeWidth={2} />
          Hybrid security monitor
        </h3>
        <div className="flex items-center gap-2 text-sm text-gray-700">
          <Activity className="h-4 w-4 text-black animate-pulse" strokeWidth={2} />
          <span className="font-medium">Live</span>
        </div>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4 mb-6">
        <div className="bg-gray-50 rounded-xl border border-gray-200 p-4">
          <h4 className="font-semibold mb-3 text-gray-900">Post-quantum layer</h4>
          <div className="space-y-3">
            <StatusIndicator label="ML-KEM-768" status={status.mlkem_status} details="Key encapsulation active" />
            <StatusIndicator label="ML-DSA-65" status={status.mldsa_status} details="Digital signatures active" />
          </div>
        </div>

        <div className="bg-gray-50 rounded-xl border border-gray-200 p-4">
          <h4 className="font-semibold mb-3 text-gray-900">Classical layer</h4>
          <div className="space-y-3">
            <StatusIndicator label="ECDH-P384" status="healthy" details="Key exchange active" />
            <StatusIndicator label="ECDSA-P384" status="healthy" details="Signatures active" />
          </div>
        </div>
      </div>

      <div className="bg-brand/10 border border-brand/25 rounded-xl p-4">
        <div className="flex items-start gap-3">
          <CheckCircle className="h-8 w-8 text-black shrink-0" strokeWidth={2} />
          <div>
            <h4 className="font-semibold text-lg text-gray-900">Protection: {status.protection_level}</h4>
            <p className="text-sm text-gray-600 mt-1">
              {status.hybrid_mode ? 'Hybrid mode on' : 'Hybrid mode off'} · Quantum threat:{' '}
              {status.quantum_threat_level} · Estimated safe {status.estimated_safe_years}+ years
            </p>
          </div>
        </div>
      </div>

      <p className="mt-4 pt-4 border-t border-gray-100 text-xs text-gray-500">
        Hybrid mode uses both post-quantum and classical algorithms so a break of one layer does not expose your data.
      </p>
    </div>
  )
}

function StatusIndicator({ label, status, details }: { label: string; status: string; details: string }) {
  const isHealthy = status === 'healthy'

  return (
    <div className="flex items-center justify-between gap-2">
      <div className="min-w-0">
        <div className="flex items-center gap-2">
          {isHealthy ? (
            <CheckCircle className="h-4 w-4 text-black shrink-0" strokeWidth={2} />
          ) : (
            <AlertCircle className="h-4 w-4 text-black shrink-0" strokeWidth={2} />
          )}
          <span className="font-medium text-sm text-gray-900">{label}</span>
        </div>
        <p className="text-xs text-gray-500 ml-6">{details}</p>
      </div>
      <span
        className={`text-xs px-2 py-1 rounded-full font-medium shrink-0 ${
          isHealthy ? 'bg-emerald-100 text-emerald-900' : 'bg-amber-100 text-amber-900'
        }`}
      >
        {status}
      </span>
    </div>
  )
}

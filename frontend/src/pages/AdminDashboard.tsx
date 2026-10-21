import { useState, useEffect, useCallback } from 'react'
import { useNavigate } from 'react-router-dom'
import type { LucideIcon } from 'lucide-react'
import {
  Shield,
  Users,
  Mail,
  RefreshCw,
  FlaskConical,
  ScrollText,
  Download,
  CheckCircle,
  XCircle,
  KeyRound,
  Layers2,
  ArrowRight,
  Sparkles,
} from 'lucide-react'
import BrandNav from '../components/BrandNav'

interface SystemStats {
  users: { total: number; admins: number; regular: number }
  messages: { total: number }
  crypto: { current_mode: string }
}

interface CryptoModeHistory {
  id: number
  previous_mode: string
  new_mode: string
  changed_by: string
  changed_at: string
  reason: string | null
}

const MODE_OPTIONS: {
  id: 'PostQuantum' | 'Classical' | 'Hybrid'
  label: string
  short: string
  desc: string
  Icon: LucideIcon
  chipClass: string
}[] = [
  {
    id: 'PostQuantum',
    label: 'Post-quantum',
    short: 'PQC',
    desc: 'ML-KEM-768 + ML-DSA — NIST-oriented lattice schemes',
    Icon: Sparkles,
    chipClass: 'bg-emerald-50 text-emerald-900 border-emerald-200',
  },
  {
    id: 'Classical',
    label: 'Classical',
    short: 'Legacy',
    desc: 'RSA + DSA — traditional public-key stack',
    Icon: KeyRound,
    chipClass: 'bg-amber-50 text-amber-900 border-amber-200',
  },
  {
    id: 'Hybrid',
    label: 'Hybrid',
    short: 'Hybrid',
    desc: 'PQC + classical combined for defense in depth',
    Icon: Layers2,
    chipClass: 'bg-[#3C5A3E]/10 text-[#2d4530] border-[#3C5A3E]/25',
  },
]

export default function AdminDashboard() {
  const navigate = useNavigate()
  const [stats, setStats] = useState<SystemStats | null>(null)
  const [currentMode, setCurrentMode] = useState<string>('')
  const [history, setHistory] = useState<CryptoModeHistory[]>([])
  const [selectedMode, setSelectedMode] = useState<string>('')
  const [reason, setReason] = useState<string>('')
  const [message, setMessage] = useState<string>('')
  const [testMessage, setTestMessage] = useState<string>('')
  const [encryptionTest, setEncryptionTest] = useState<string>('')
  const [refreshing, setRefreshing] = useState(false)

  const fetchStats = useCallback(async () => {
    try {
      const response = await fetch('/api/v1/admin/stats')
      const data = await response.json()
      setStats(data)
    } catch (error) {
      console.error('Failed to fetch stats:', error)
    }
  }, [])

  const fetchCurrentMode = useCallback(async () => {
    try {
      const response = await fetch('/api/v1/admin/crypto-mode')
      const data = await response.json()
      setCurrentMode(data.current_mode)
      setSelectedMode(data.current_mode)
    } catch (error) {
      console.error('Failed to fetch crypto mode:', error)
    }
  }, [])

  const fetchHistory = useCallback(async () => {
    try {
      const response = await fetch('/api/v1/admin/crypto-mode/history')
      const data = await response.json()
      setHistory(data)
    } catch (error) {
      console.error('Failed to fetch history:', error)
    }
  }, [])

  useEffect(() => {
    const adminToken = localStorage.getItem('admin_token')
    if (!adminToken) {
      navigate('/admin-login')
      return
    }
    fetchStats()
    fetchCurrentMode()
    fetchHistory()
  }, [navigate, fetchStats, fetchCurrentMode, fetchHistory])

  const refreshAll = async () => {
    setRefreshing(true)
    await Promise.all([fetchStats(), fetchCurrentMode(), fetchHistory()])
    setRefreshing(false)
  }

  const handleModeChange = async () => {
    try {
      const response = await fetch('/api/v1/admin/crypto-mode', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ mode: selectedMode, reason: reason || 'Admin mode change' }),
      })

      if (!response.ok) {
        const err = await response.json()
        throw new Error(err.error?.message || 'Failed to change mode')
      }

      const data = await response.json()
      setMessage(
        `Success. Previous: ${data.previous_mode} → Current: ${data.new_mode}. New messages will use ${data.new_mode}.`
      )
      setReason('')
      setTimeout(() => {
        fetchCurrentMode()
        fetchHistory()
        fetchStats()
        setMessage('')
      }, 5000)
    } catch (error: unknown) {
      setMessage(`Failed: ${error instanceof Error ? error.message : 'Could not change mode'}`)
    }
  }

  const downloadSystemReport = async () => {
    try {
      const token = localStorage.getItem('admin_token')
      const response = await fetch('/api/v1/admin/system-report', {
        headers: token ? { Authorization: `Bearer ${token}` } : {},
      })
      if (!response.ok) throw new Error(`Report failed (${response.status})`)
      const data = await response.json()
      const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' })
      const url = URL.createObjectURL(blob)
      const a = document.createElement('a')
      a.href = url
      const stamp = new Date().toISOString().slice(0, 19).replace(/:/g, '-')
      a.download = `qumail-system-report-${stamp}.json`
      a.click()
      URL.revokeObjectURL(url)
    } catch (e) {
      setMessage(`Could not download system report: ${e instanceof Error ? e.message : 'Unknown error'}`)
    }
  }

  const handleTestEncryption = async () => {
    if (!testMessage.trim()) {
      setEncryptionTest('Enter a message to test.')
      return
    }
    setEncryptionTest('Checking current mode…')
    try {
      const response = await fetch('/api/v1/admin/crypto-mode')
      const data = await response.json()
      const mode = data.current_mode
      const algorithms: Record<string, string> = {
        PostQuantum: 'ML-KEM-768 + ML-DSA',
        Classical: 'RSA-2048 + DSA',
        Hybrid: 'PQC + classical combined',
      }
      setEncryptionTest(
        `OK — mode: ${mode}. Algorithms: ${algorithms[mode] ?? mode}. Test text: "${testMessage}".`
      )
    } catch {
      setEncryptionTest('Encryption test failed.')
    }
  }

  const modeMeta = (m: string) => MODE_OPTIONS.find((o) => o.id === m)

  return (
    <div className="min-h-screen flex flex-col bg-canvas">
      <BrandNav variant="admin" />

      <div className="border-b border-black/[0.06] bg-white/80 backdrop-blur-sm">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 py-6 flex flex-col lg:flex-row lg:items-center lg:justify-between gap-6">
          <div className="flex items-start gap-4">
            <div className="rounded-2xl bg-brand p-3 shadow-md shadow-brand/20">
              <Shield className="h-8 w-8 text-white" strokeWidth={1.75} aria-hidden />
            </div>
            <div>
              <p className="text-xs font-semibold uppercase tracking-wider text-brand">Administrator</p>
              <h1 className="text-2xl sm:text-3xl font-bold text-gray-900 tracking-tight">Control panel</h1>
              <p className="text-sm text-gray-600 mt-1 max-w-xl">
                System metrics, cryptography policy, and audit trail for this QuMail instance.
              </p>
            </div>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={refreshAll}
              disabled={refreshing}
              className="inline-flex items-center gap-2 px-4 py-2.5 rounded-xl border border-gray-200 bg-white text-gray-800 text-sm font-semibold shadow-sm hover:bg-gray-50 hover:border-gray-300 transition disabled:opacity-60"
            >
              <RefreshCw className={`h-4 w-4 text-black ${refreshing ? 'animate-spin' : ''}`} strokeWidth={2} />
              Refresh data
            </button>
            <button
              type="button"
              onClick={downloadSystemReport}
              className="inline-flex items-center gap-2 px-4 py-2.5 rounded-xl bg-brand text-white text-sm font-semibold shadow-md shadow-brand/25 hover:opacity-95 transition"
            >
              <Download className="h-4 w-4" strokeWidth={2} />
              Export report
            </button>
          </div>
        </div>
      </div>

      <div className="max-w-7xl mx-auto px-4 sm:px-6 py-8 w-full flex-1 space-y-8">
        {/* KPI row */}
        <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
          <StatCard
            label="Registered users"
            value={stats?.users.total ?? '—'}
            hint="All accounts in database"
            icon={Users}
          />
          <StatCard
            label="Messages stored"
            value={stats?.messages.total ?? '—'}
            hint="Total rows in messages table"
            icon={Mail}
          />
          <div className="relative overflow-hidden rounded-2xl border border-black/[0.06] bg-white p-6 shadow-sm ring-1 ring-black/[0.02]">
            <div className="absolute right-0 top-0 h-24 w-24 translate-x-6 -translate-y-6 rounded-full bg-brand/5" aria-hidden />
            <div className="relative flex items-start justify-between gap-3">
              <div>
                <p className="text-xs font-semibold uppercase tracking-wide text-gray-500">Active crypto mode</p>
                <p className="mt-2 text-2xl font-bold text-gray-900 tabular-nums">
                  {currentMode ? modeMeta(currentMode)?.label ?? currentMode : '…'}
                </p>
                <p className="mt-1 text-sm text-gray-600">{currentMode && modeMeta(currentMode)?.desc.split(' —')[0]}</p>
              </div>
              <div className="rounded-xl bg-gray-100 p-3">
                <RefreshCw className="h-6 w-6 text-black" strokeWidth={1.75} />
              </div>
            </div>
            {currentMode && (
              <span
                className={`mt-4 inline-flex items-center rounded-lg border px-2.5 py-1 text-xs font-semibold ${modeMeta(currentMode)?.chipClass ?? 'bg-gray-100 text-gray-800 border-gray-200'}`}
              >
                Live configuration
              </span>
            )}
          </div>
        </div>

        {/* Crypto policy */}
        <section className="rounded-2xl border border-black/[0.06] bg-white shadow-sm ring-1 ring-black/[0.02] overflow-hidden">
          <div className="border-b border-gray-100 bg-gray-50/80 px-6 py-4 sm:px-8">
            <h2 className="text-lg font-bold text-gray-900 flex items-center gap-2">
              <RefreshCw className="h-5 w-5 text-black" strokeWidth={2} />
              Cryptography mode
            </h2>
            <p className="text-sm text-gray-600 mt-1">Choose how new material is processed server-side. Existing ciphertext is unchanged.</p>
          </div>
          <div className="p-6 sm:p-8">
            {message && (
              <div
                role="status"
                className={`mb-8 flex gap-3 rounded-xl border p-4 ${
                  message.startsWith('Success')
                    ? 'border-emerald-200 bg-emerald-50/80'
                    : 'border-red-200 bg-red-50/80'
                }`}
              >
                {message.startsWith('Success') ? (
                  <CheckCircle className="h-5 w-5 text-black shrink-0 mt-0.5" strokeWidth={2} />
                ) : (
                  <XCircle className="h-5 w-5 text-black shrink-0 mt-0.5" strokeWidth={2} />
                )}
                <p className="text-sm font-medium text-gray-900 leading-relaxed">{message}</p>
              </div>
            )}

            <p className="text-xs font-semibold uppercase tracking-wide text-gray-500 mb-3">Select target mode</p>
            <div className="grid grid-cols-1 md:grid-cols-3 gap-4 mb-8">
              {MODE_OPTIONS.map(({ id, label, desc, Icon, chipClass }) => {
                const isSelected = selectedMode === id
                const isLive = currentMode === id
                return (
                  <button
                    key={id}
                    type="button"
                    onClick={() => setSelectedMode(id)}
                    className={`group relative text-left rounded-2xl border-2 p-5 transition-all ${
                      isSelected
                        ? 'border-brand bg-brand/[0.06] shadow-md ring-2 ring-brand/20'
                        : 'border-gray-200 bg-white hover:border-gray-300 hover:shadow-sm'
                    }`}
                  >
                    {isLive && (
                      <span className="absolute top-3 right-3 text-[10px] font-bold uppercase tracking-wide text-brand bg-white border border-brand/30 px-2 py-0.5 rounded-md">
                        Current
                      </span>
                    )}
                    <div className={`inline-flex rounded-xl p-2.5 mb-3 ${chipClass} border`}>
                      <Icon className="h-6 w-6 text-black" strokeWidth={1.75} />
                    </div>
                    <h3 className="text-base font-bold text-gray-900">{label}</h3>
                    <p className="text-sm text-gray-600 mt-1.5 leading-snug">{desc}</p>
                    {isSelected && (
                      <p className="mt-3 text-xs font-semibold text-brand">Selected for apply</p>
                    )}
                  </button>
                )
              })}
            </div>

            <label htmlFor="admin-mode-reason" className="block text-sm font-semibold text-gray-800 mb-2">
              Change note <span className="font-normal text-gray-500">(optional)</span>
            </label>
            <input
              id="admin-mode-reason"
              type="text"
              value={reason}
              onChange={(e) => setReason(e.target.value)}
              placeholder="e.g. Scheduled migration to hybrid"
              className="w-full px-4 py-3 rounded-xl border border-gray-200 bg-gray-50/80 text-gray-900 placeholder:text-gray-400 mb-6 focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition-shadow"
            />
            <button
              type="button"
              onClick={handleModeChange}
              disabled={selectedMode === currentMode}
              className={`w-full sm:w-auto min-w-[200px] py-3.5 px-8 rounded-xl font-semibold text-sm transition shadow-sm ${
                selectedMode === currentMode
                  ? 'bg-gray-100 text-gray-400 cursor-not-allowed border border-gray-200'
                  : 'bg-brand text-white hover:opacity-95 shadow-md shadow-brand/20'
              }`}
            >
              {selectedMode === currentMode ? 'Already active — pick another mode' : `Apply ${modeMeta(selectedMode)?.label ?? selectedMode}`}
            </button>
          </div>
        </section>

        <div className="grid grid-cols-1 lg:grid-cols-5 gap-8">
          {/* Encryption test */}
          <section className="lg:col-span-2 rounded-2xl border border-black/[0.06] bg-white shadow-sm ring-1 ring-black/[0.02] overflow-hidden flex flex-col">
            <div className="border-b border-gray-100 bg-gray-50/80 px-6 py-4">
              <h2 className="text-lg font-bold text-gray-900 flex items-center gap-2">
                <FlaskConical className="h-5 w-5 text-black" strokeWidth={2} />
                Quick check
              </h2>
              <p className="text-sm text-gray-600 mt-1">Verify which algorithms apply to new traffic at this moment.</p>
            </div>
            <div className="p-6 flex flex-col flex-1">
              <label htmlFor="admin-test-msg" className="text-sm font-semibold text-gray-800 mb-2">
                Sample plaintext
              </label>
              <input
                id="admin-test-msg"
                type="text"
                value={testMessage}
                onChange={(e) => setTestMessage(e.target.value)}
                placeholder="Type any sample string…"
                className="w-full px-4 py-3 rounded-xl border border-gray-200 bg-gray-50/80 text-gray-900 mb-4 focus:ring-2 focus:ring-brand/40 outline-none"
              />
              <button
                type="button"
                onClick={handleTestEncryption}
                className="w-full py-3 rounded-xl bg-gray-900 text-white text-sm font-semibold hover:bg-gray-800 transition mb-4"
              >
                Run check
              </button>
              {encryptionTest && (
                <div className="flex-1 min-h-[100px] rounded-xl border border-gray-200 bg-gray-50 p-4 text-sm text-gray-800 leading-relaxed font-mono">
                  {encryptionTest}
                </div>
              )}
            </div>
          </section>

          {/* History */}
          <section className="lg:col-span-3 rounded-2xl border border-black/[0.06] bg-white shadow-sm ring-1 ring-black/[0.02] overflow-hidden flex flex-col min-h-[320px]">
            <div className="border-b border-gray-100 bg-gray-50/80 px-6 py-4 flex items-center justify-between gap-2">
              <div>
                <h2 className="text-lg font-bold text-gray-900 flex items-center gap-2">
                  <ScrollText className="h-5 w-5 text-black" strokeWidth={2} />
                  Audit log
                </h2>
                <p className="text-sm text-gray-600 mt-1">Crypto mode transitions (newest first)</p>
              </div>
              <span className="text-xs font-medium text-gray-500 tabular-nums bg-white border border-gray-200 px-2.5 py-1 rounded-lg">
                {history.length} {history.length === 1 ? 'entry' : 'entries'}
              </span>
            </div>
            <div className="p-0 flex-1 overflow-hidden flex flex-col">
              {history.length === 0 ? (
                <div className="flex flex-col items-center justify-center py-16 px-6 text-center text-gray-500">
                  <ScrollText className="h-12 w-12 text-black/15 mb-3" strokeWidth={1.25} />
                  <p className="font-medium text-gray-700">No mode changes recorded yet</p>
                  <p className="text-sm mt-1 max-w-sm">When you switch modes, each change appears here with actor and note.</p>
                </div>
              ) : (
                <div className="overflow-x-auto">
                  <table className="w-full text-sm">
                    <thead>
                      <tr className="border-b border-gray-100 text-left text-xs font-semibold uppercase tracking-wide text-gray-500 bg-gray-50/50">
                        <th className="px-6 py-3">Transition</th>
                        <th className="px-4 py-3 hidden sm:table-cell">When</th>
                        <th className="px-6 py-3 hidden md:table-cell">Actor</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-gray-100">
                      {history.map((entry) => (
                        <tr key={entry.id} className="hover:bg-gray-50/80 transition-colors">
                          <td className="px-6 py-4">
                            <div className="flex flex-wrap items-center gap-2 font-medium text-gray-900">
                              <span className="inline-flex items-center rounded-md bg-gray-100 px-2 py-0.5 text-xs">
                                {entry.previous_mode}
                              </span>
                              <ArrowRight className="h-4 w-4 text-gray-400 shrink-0" strokeWidth={2} />
                              <span className="inline-flex items-center rounded-md bg-brand/10 text-brand px-2 py-0.5 text-xs font-semibold border border-brand/20">
                                {entry.new_mode}
                              </span>
                            </div>
                            {entry.reason && (
                              <p className="mt-2 text-xs text-gray-600 line-clamp-2">{entry.reason}</p>
                            )}
                            <p className="mt-2 text-xs text-gray-500 sm:hidden">
                              {new Date(entry.changed_at).toLocaleString()}
                            </p>
                          </td>
                          <td className="px-4 py-4 text-gray-600 tabular-nums hidden sm:table-cell whitespace-nowrap">
                            {new Date(entry.changed_at).toLocaleString()}
                          </td>
                          <td className="px-6 py-4 text-gray-800 hidden md:table-cell">
                            <span className="font-medium">{entry.changed_by}</span>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>
          </section>
        </div>
      </div>
    </div>
  )
}

function StatCard({
  label,
  value,
  hint,
  icon: Icon,
}: {
  label: string
  value: string | number
  hint: string
  icon: LucideIcon
}) {
  return (
    <div className="rounded-2xl border border-black/[0.06] bg-white p-6 shadow-sm ring-1 ring-black/[0.02] hover:shadow-md transition-shadow">
      <div className="flex items-start justify-between gap-3">
        <div>
          <p className="text-xs font-semibold uppercase tracking-wide text-gray-500">{label}</p>
          <p className="mt-2 text-3xl font-bold text-gray-900 tabular-nums tracking-tight">{value}</p>
          <p className="mt-2 text-xs text-gray-500 leading-relaxed">{hint}</p>
        </div>
        <div className="rounded-xl bg-gray-100 p-3 shrink-0">
          <Icon className="h-6 w-6 text-black" strokeWidth={1.75} />
        </div>
      </div>
    </div>
  )
}

import { useCallback, useEffect, useState } from 'react'
import { X, CheckCircle2, XCircle, Info, ShieldAlert, Loader2, RotateCcw } from 'lucide-react'

type Item = { label: string; value: string; mono?: boolean; ok?: boolean }
type Step = {
  key: string
  title: string
  status: 'ok' | 'failed' | 'info'
  ms: number | null
  summary: string
  items: Item[]
}
type Checks = {
  decrypt_ok: boolean
  decrypt_error: string | null
  ml_dsa_ok: boolean
  ecdsa_ok: boolean
  protection_level: string
}
type Trace = {
  message_id: string
  crypto_mode: string
  sender: { username: string }
  recipient: { username: string }
  steps: Step[]
  manifest: {
    providers?: { algorithm: string; library: string; version: string }[]
    warnings?: string[]
  } | null
}
type TamperTarget = 'ciphertext' | 'ml_dsa_signature' | 'ecdsa_signature'
type TamperResult = {
  target: TamperTarget
  flipped: { byte_index: number; of_bytes: number; before: string; after: string }
  original: Checks
  tampered: Checks
  explanation: string
}

const TAMPER_BUTTONS: { target: TamperTarget; label: string }[] = [
  { target: 'ciphertext', label: 'Tamper ciphertext' },
  { target: 'ml_dsa_signature', label: 'Forge ML-DSA signature' },
  { target: 'ecdsa_signature', label: 'Forge ECDSA signature' },
]

// Which pipeline steps a tamper result turns red.
function failedSteps(t: TamperResult | null): Set<string> {
  const failed = new Set<string>()
  if (!t) return failed
  if (!t.tampered.decrypt_ok) failed.add('decrypt')
  if (!t.tampered.ml_dsa_ok || !t.tampered.ecdsa_ok) failed.add('verify')
  if (t.target === 'ciphertext') failed.add('aes')
  else failed.add('sign')
  return failed
}

function StatusIcon({ status }: { status: Step['status'] }) {
  if (status === 'ok') return <CheckCircle2 className="h-5 w-5 text-emerald-600" />
  if (status === 'failed') return <XCircle className="h-5 w-5 text-red-600" />
  return <Info className="h-5 w-5 text-gray-400" />
}

function CheckRow({ label, ok }: { label: string; ok: boolean }) {
  return (
    <div className="flex items-center justify-between text-sm">
      <span className="text-gray-700">{label}</span>
      <span className={`font-semibold ${ok ? 'text-emerald-700' : 'text-red-700'}`}>{ok ? 'passes' : 'FAILS'}</span>
    </div>
  )
}

export default function MessageInspector({ messageId, onClose }: { messageId: string; onClose: () => void }) {
  const [trace, setTrace] = useState<Trace | null>(null)
  const [error, setError] = useState('')
  const [tamper, setTamper] = useState<TamperResult | null>(null)
  const [tampering, setTampering] = useState<TamperTarget | null>(null)

  useEffect(() => {
    setTrace(null)
    setTamper(null)
    setError('')
    fetch(`/api/v1/messages/${messageId}/trace`)
      .then(async (r) => {
        const data = await r.json()
        if (!r.ok) throw new Error(data.error?.message || 'Could not load the trace')
        setTrace(data)
      })
      .catch((e) => setError(e instanceof Error ? e.message : 'Could not load the trace'))
  }, [messageId])

  const runTamper = useCallback(
    async (target: TamperTarget) => {
      setTampering(target)
      try {
        const r = await fetch(`/api/v1/messages/${messageId}/tamper`, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ target }),
        })
        const data = await r.json()
        if (!r.ok) throw new Error(data.error?.message || 'Tamper check failed')
        setTamper(data)
      } catch (e) {
        setError(e instanceof Error ? e.message : 'Tamper check failed')
      } finally {
        setTampering(null)
      }
    },
    [messageId],
  )

  const red = failedSteps(tamper)

  return (
    <div className="fixed inset-0 z-[60] flex justify-end bg-black/30" onClick={onClose}>
      <aside
        className="h-full w-full max-w-xl overflow-y-auto bg-white shadow-2xl"
        onClick={(e) => e.stopPropagation()}
        aria-label="Message inspector"
      >
        <header className="sticky top-0 z-10 flex items-start justify-between gap-4 border-b bg-white px-5 py-4">
          <div>
            <h2 className="text-lg font-bold text-gray-900">Under the hood</h2>
            {trace && (
              <p className="text-xs text-gray-500">
                {trace.sender.username} → {trace.recipient.username} · mode {trace.crypto_mode} · id{' '}
                <span className="font-mono">{trace.message_id.slice(0, 8)}</span>
              </p>
            )}
          </div>
          <button onClick={onClose} className="rounded-lg p-1.5 hover:bg-gray-100" aria-label="Close inspector">
            <X className="h-5 w-5" />
          </button>
        </header>

        {error && <p className="m-5 rounded-lg bg-red-50 p-3 text-sm text-red-800">{error}</p>}
        {!trace && !error && (
          <div className="flex items-center gap-2 p-5 text-sm text-gray-500">
            <Loader2 className="h-4 w-4 animate-spin" /> Running the checks…
          </div>
        )}

        {trace && (
          <div className="space-y-5 p-5">
            <ol className="relative space-y-3 border-l-2 border-gray-200 pl-5">
              {trace.steps.map((step) => {
                const status = red.has(step.key) ? 'failed' : step.status
                return (
                  <li
                    key={step.key}
                    className={`rounded-xl border p-3 transition-colors ${
                      status === 'failed' ? 'border-red-300 bg-red-50' : 'border-gray-200 bg-white'
                    }`}
                  >
                    <span className="absolute -left-[11px] mt-0.5 rounded-full bg-white">
                      <StatusIcon status={status} />
                    </span>
                    <div className="flex items-baseline justify-between gap-3">
                      <h3 className="text-sm font-semibold text-gray-900">{step.title}</h3>
                      {typeof step.ms === 'number' && (
                        <span className="shrink-0 text-xs tabular-nums text-gray-500">{step.ms.toFixed(3)} ms</span>
                      )}
                    </div>
                    <p className="mt-0.5 text-xs text-gray-600">{step.summary}</p>
                    <dl className="mt-2 space-y-1">
                      {step.items.map((item) => (
                        <div key={item.label} className="flex justify-between gap-3 text-xs">
                          <dt className="shrink-0 text-gray-500">{item.label}</dt>
                          <dd
                            className={`truncate text-right ${item.mono ? 'font-mono' : ''} ${
                              item.ok === false ? 'font-semibold text-red-700' : item.ok ? 'text-emerald-700' : 'text-gray-800'
                            }`}
                            title={item.value}
                          >
                            {item.value}
                          </dd>
                        </div>
                      ))}
                    </dl>
                  </li>
                )
              })}
            </ol>

            <section className="rounded-xl border border-amber-200 bg-amber-50 p-4">
              <div className="flex items-center gap-2">
                <ShieldAlert className="h-5 w-5 text-amber-700" />
                <h3 className="text-sm font-bold text-amber-900">Tamper demo</h3>
              </div>
              <p className="mt-1 text-xs text-amber-900/80">
                Flips one bit in a copy of this message and runs the real checks on it. The stored message is not changed.
              </p>
              <div className="mt-3 flex flex-wrap gap-2">
                {TAMPER_BUTTONS.map((b) => (
                  <button
                    key={b.target}
                    onClick={() => runTamper(b.target)}
                    disabled={tampering !== null}
                    className="rounded-lg bg-amber-900 px-3 py-1.5 text-xs font-semibold text-white hover:bg-amber-800 disabled:opacity-50"
                  >
                    {tampering === b.target ? 'Checking…' : b.label}
                  </button>
                ))}
                {tamper && (
                  <button
                    onClick={() => setTamper(null)}
                    className="inline-flex items-center gap-1 rounded-lg border border-amber-900/30 px-3 py-1.5 text-xs font-semibold text-amber-900"
                  >
                    <RotateCcw className="h-3.5 w-3.5" /> Reset
                  </button>
                )}
              </div>

              {tamper && (
                <div className="mt-4 space-y-3">
                  <p className="text-xs text-gray-700">
                    Flipped byte {tamper.flipped.byte_index} of {tamper.flipped.of_bytes}:{' '}
                    <span className="font-mono">{tamper.flipped.before}</span> →{' '}
                    <span className="font-mono">{tamper.flipped.after}</span>
                  </p>
                  <div className="grid grid-cols-2 gap-3">
                    {(['original', 'tampered'] as const).map((which) => {
                      const c = tamper[which]
                      return (
                        <div key={which} className="rounded-lg bg-white p-3">
                          <p className="mb-2 text-xs font-bold uppercase tracking-wide text-gray-500">{which}</p>
                          <CheckRow label="Decrypt" ok={c.decrypt_ok} />
                          <CheckRow label="ML-DSA" ok={c.ml_dsa_ok} />
                          <CheckRow label="ECDSA" ok={c.ecdsa_ok} />
                          <p className="mt-2 text-[11px] text-gray-500">{c.protection_level}</p>
                        </div>
                      )
                    })}
                  </div>
                  {tamper.tampered.decrypt_error && (
                    <p className="font-mono text-xs text-red-700">{tamper.tampered.decrypt_error}</p>
                  )}
                  <p className="text-sm text-gray-800">{tamper.explanation}</p>
                </div>
              )}
            </section>

            {trace.manifest?.providers && (
              <section>
                <h3 className="mb-2 text-sm font-bold text-gray-900">Libraries used</h3>
                <ul className="space-y-1 text-xs">
                  {trace.manifest.providers.map((p) => (
                    <li key={p.algorithm} className="flex justify-between gap-3">
                      <span className="text-gray-700">{p.algorithm}</span>
                      <span className="font-mono text-gray-500">
                        {p.library} {p.version}
                      </span>
                    </li>
                  ))}
                </ul>
              </section>
            )}
            {!trace.manifest && (
              <p className="text-xs text-gray-500">
                This message was sent before timings were recorded, so send-time timings are not shown.
              </p>
            )}
          </div>
        )}
      </aside>
    </div>
  )
}

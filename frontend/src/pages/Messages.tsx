import { useEffect } from 'react'
import { useNavigate } from 'react-router-dom'
import { Send, Clock, Shield } from 'lucide-react'
import BrandNav from '../components/BrandNav'

export default function Messages() {
  const navigate = useNavigate()
  useEffect(() => {
    if (!localStorage.getItem('token')) navigate('/login', { replace: true })
  }, [navigate])

  return (
    <div className="min-h-screen flex flex-col bg-canvas">
      <BrandNav variant="app" />

      <main className="flex-1 container mx-auto px-4 py-8 max-w-7xl w-full">
        <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6 sm:p-8 mb-6">
          <h2 className="text-3xl font-bold text-gray-900">Messages</h2>
          <p className="text-gray-600 mt-1">Compose and review encrypted mail (demo UI)</p>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
          <div className="lg:col-span-1 bg-white rounded-2xl shadow-lg border border-black/5 p-4">
            <h3 className="font-semibold text-gray-900 mb-4 flex items-center gap-2">
              <Shield className="h-5 w-5 text-black" strokeWidth={2} />
              Inbox
            </h3>
            <div className="space-y-2">
              <MessagePreview sender="alice@example.com" preview="Welcome to QuMail!" time="5m ago" locked={false} />
              <MessagePreview sender="bob@example.com" preview="Time-locked message" time="Unlocks in 2h" locked />
            </div>
          </div>

          <div className="lg:col-span-2 space-y-6">
            <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6">
              <h3 className="font-semibold mb-4 flex items-center gap-2 text-gray-900">
                <Send className="h-5 w-5 text-black" strokeWidth={2} />
                Compose message
              </h3>
              <form className="space-y-4">
                <div>
                  <label className="block text-sm font-semibold text-gray-800 mb-2">Recipient</label>
                  <input
                    type="email"
                    className="w-full px-4 py-3 rounded-xl border border-gray-200 bg-gray-50 text-gray-900 focus:ring-2 focus:ring-brand outline-none"
                    placeholder="recipient@example.com"
                  />
                </div>
                <div>
                  <label className="block text-sm font-semibold text-gray-800 mb-2">Message</label>
                  <textarea
                    className="w-full px-4 py-3 rounded-xl border border-gray-200 bg-gray-50 text-gray-900 focus:ring-2 focus:ring-brand outline-none h-32 resize-y"
                    placeholder="Your quantum-safe message…"
                  />
                </div>
                <label className="flex items-center gap-2 text-sm text-gray-700">
                  <input type="checkbox" className="rounded border-gray-300 text-brand focus:ring-brand" />
                  <Clock className="h-4 w-4 text-black shrink-0" strokeWidth={2} />
                  Time-lock this message
                </label>
                <button
                  type="submit"
                  className="w-full bg-brand hover:opacity-95 text-white font-semibold py-3 px-4 rounded-xl transition flex items-center justify-center gap-2"
                >
                  <Send className="h-4 w-4" strokeWidth={2} />
                  Send encrypted message
                </button>
              </form>
            </div>

            <div className="bg-gray-50 rounded-2xl border border-gray-200 p-4 flex gap-3">
              <Shield className="h-5 w-5 text-black shrink-0 mt-0.5" strokeWidth={2} />
              <div className="text-sm text-gray-700">
                <p className="font-semibold text-gray-900 mb-1">Hybrid encryption</p>
                <p>
                  Messages use ML-KEM-768 + ECDH-P384 and signatures ML-DSA-65 + ECDSA-P384 when the backend is in hybrid
                  mode.
                </p>
              </div>
            </div>
          </div>
        </div>
      </main>
    </div>
  )
}

function MessagePreview({
  sender,
  preview,
  time,
  locked,
}: {
  sender: string
  preview: string
  time: string
  locked: boolean
}) {
  return (
    <div className="p-3 bg-gray-50 rounded-xl border border-gray-100 hover:border-gray-200 cursor-pointer transition">
      <div className="flex items-center justify-between mb-1">
        <span className="font-medium text-sm text-gray-900">{sender}</span>
        {locked && <Clock className="h-4 w-4 text-black" strokeWidth={2} />}
      </div>
      <p className="text-sm text-gray-600 truncate">{preview}</p>
      <span className="text-xs text-gray-400">{time}</span>
    </div>
  )
}

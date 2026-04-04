import { useState } from 'react'
import { useNavigate } from 'react-router-dom'
import { Shield, User, KeyRound, AlertCircle } from 'lucide-react'
import BrandNav from '../components/BrandNav'

export default function AdminLogin() {
  const navigate = useNavigate()
  const [username, setUsername] = useState('')
  const [password, setPassword] = useState('')
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(false)

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    setError('')
    setLoading(true)

    try {
      if (username === 'systemadmin' && password === 'Admin@QuMail2025!') {
        localStorage.setItem('admin_token', 'admin-access-granted')
        navigate('/admin-dashboard')
      } else {
        throw new Error('Invalid admin credentials')
      }
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Login failed')
    } finally {
      setLoading(false)
    }
  }

  return (
    <div className="min-h-screen flex flex-col">
      <BrandNav variant="marketing" />

      <div className="flex-1 flex items-center justify-center px-4 py-10 bg-canvas">
        <div className="w-full max-w-md">
          <div className="bg-white rounded-2xl shadow-xl border border-black/5 p-8 sm:p-10">
            <div className="flex items-center gap-3 mb-2">
              <Shield className="h-10 w-10 text-black shrink-0" strokeWidth={1.75} />
              <div>
                <h1 className="text-2xl font-bold text-gray-900">Admin sign in</h1>
                <p className="text-sm text-gray-600">Authorized personnel only</p>
              </div>
            </div>

            {error && (
              <div className="mt-6 p-4 bg-red-50 border border-red-200 rounded-xl flex gap-3">
                <AlertCircle className="h-5 w-5 text-black shrink-0 mt-0.5" strokeWidth={2} />
                <div>
                  <p className="font-medium text-gray-900 text-sm">Access denied</p>
                  <p className="text-sm text-gray-600 mt-1">{error}</p>
                </div>
              </div>
            )}

            <form onSubmit={handleSubmit} className="mt-8 space-y-5">
              <div>
                <label className="block text-sm font-semibold text-gray-800 mb-2">Admin username</label>
                <div className="relative">
                  <User
                    className="absolute left-3 top-1/2 -translate-y-1/2 h-5 w-5 text-black pointer-events-none"
                    strokeWidth={2}
                  />
                  <input
                    type="text"
                    value={username}
                    onChange={(e) => setUsername(e.target.value)}
                    className="w-full pl-11 pr-4 py-3 rounded-xl border border-gray-200 bg-gray-50 text-gray-900 placeholder:text-gray-400 focus:ring-2 focus:ring-brand outline-none"
                    placeholder="Username"
                    required
                    autoComplete="username"
                  />
                </div>
              </div>

              <div>
                <label className="block text-sm font-semibold text-gray-800 mb-2">Admin password</label>
                <div className="relative">
                  <KeyRound
                    className="absolute left-3 top-1/2 -translate-y-1/2 h-5 w-5 text-black pointer-events-none"
                    strokeWidth={2}
                  />
                  <input
                    type="password"
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                    className="w-full pl-11 pr-4 py-3 rounded-xl border border-gray-200 bg-gray-50 text-gray-900 placeholder:text-gray-400 focus:ring-2 focus:ring-brand outline-none"
                    placeholder="Password"
                    required
                    autoComplete="current-password"
                  />
                </div>
              </div>

              <button
                type="submit"
                disabled={loading}
                className="w-full bg-brand hover:opacity-95 disabled:opacity-60 text-white font-semibold py-3 rounded-xl transition"
              >
                {loading ? 'Signing in…' : 'Enter control panel'}
              </button>
            </form>

            <div className="mt-8 pt-6 border-t border-gray-100 text-center">
              <button
                type="button"
                onClick={() => navigate('/login')}
                className="text-sm font-medium text-brand hover:underline"
              >
                ← Back to user login
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}

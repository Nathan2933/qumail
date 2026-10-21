import { User, Mail, Lock, CheckCircle, AlertCircle } from 'lucide-react'
import { useState } from 'react'
import { useNavigate } from 'react-router-dom'
import BrandNav from '../components/BrandNav'

export default function Register() {
  const [username, setUsername] = useState('')
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState('')
  const [success, setSuccess] = useState(false)
  const navigate = useNavigate()

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    setLoading(true)
    setError('')
    setSuccess(false)

    try {
      const response = await fetch('/api/v1/auth/register', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({ username, email, password }),
      })

      const data = await response.json()

      if (response.ok) {
        setSuccess(true)
        localStorage.setItem('token', data.token)
        localStorage.setItem('user', JSON.stringify(data.user))
        setTimeout(() => {
          navigate('/')
        }, 1500)
      } else {
        setError(data.error?.message || 'Registration failed. Please try again.')
      }
    } catch (err) {
      console.error('Registration error:', err)
      if (err instanceof TypeError && err.message.includes('Failed to fetch')) {
        setError('Cannot connect to backend. Is it running on http://localhost:8081?')
      } else {
        setError('Network error. Please check if the backend is running.')
      }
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
            <h1 className="text-2xl font-bold text-gray-900">Create account</h1>
            <p className="text-gray-600 text-sm mt-1 mb-8">Join QuMail with quantum-ready keys</p>

            {success && (
              <div className="mb-6 p-4 bg-emerald-50 border border-emerald-200 rounded-xl flex gap-3">
                <CheckCircle className="h-5 w-5 text-black shrink-0 mt-0.5" strokeWidth={2} />
                <div>
                  <p className="font-medium text-gray-900 text-sm">Account created</p>
                  <p className="text-sm text-gray-600 mt-1">PQC keys generated. Redirecting…</p>
                </div>
              </div>
            )}

            {error && (
              <div className="mb-6 p-4 bg-red-50 border border-red-200 rounded-xl flex gap-3">
                <AlertCircle className="h-5 w-5 text-black shrink-0 mt-0.5" strokeWidth={2} />
                <div>
                  <p className="font-medium text-gray-900 text-sm">Registration failed</p>
                  <p className="text-sm text-gray-600 mt-1">{error}</p>
                </div>
              </div>
            )}

            <form className="space-y-5" onSubmit={handleSubmit}>
              <div>
                <label htmlFor="username" className="block text-sm font-semibold text-gray-800 mb-2">
                  Username
                </label>
                <div className="relative">
                  <User
                    className="absolute left-3 top-1/2 -translate-y-1/2 h-5 w-5 text-black pointer-events-none"
                    strokeWidth={2}
                  />
                  <input
                    type="text"
                    id="username"
                    value={username}
                    onChange={(e) => setUsername(e.target.value)}
                    className="w-full pl-11 pr-4 py-3 rounded-xl border border-gray-200 bg-gray-50 text-gray-900 placeholder:text-gray-400 focus:ring-2 focus:ring-brand focus:border-transparent outline-none"
                    placeholder="johndoe"
                    required
                    disabled={loading || success}
                  />
                </div>
              </div>

              <div>
                <label htmlFor="email" className="block text-sm font-semibold text-gray-800 mb-2">
                  Email
                </label>
                <div className="relative">
                  <Mail
                    className="absolute left-3 top-1/2 -translate-y-1/2 h-5 w-5 text-black pointer-events-none"
                    strokeWidth={2}
                  />
                  <input
                    type="email"
                    id="email"
                    value={email}
                    onChange={(e) => setEmail(e.target.value)}
                    className="w-full pl-11 pr-4 py-3 rounded-xl border border-gray-200 bg-gray-50 text-gray-900 placeholder:text-gray-400 focus:ring-2 focus:ring-brand focus:border-transparent outline-none"
                    placeholder="you@example.com"
                    required
                    disabled={loading || success}
                  />
                </div>
              </div>

              <div>
                <label htmlFor="password" className="block text-sm font-semibold text-gray-800 mb-2">
                  Password
                </label>
                <div className="relative">
                  <Lock
                    className="absolute left-3 top-1/2 -translate-y-1/2 h-5 w-5 text-black pointer-events-none"
                    strokeWidth={2}
                  />
                  <input
                    type="password"
                    id="password"
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                    className="w-full pl-11 pr-4 py-3 rounded-xl border border-gray-200 bg-gray-50 text-gray-900 placeholder:text-gray-400 focus:ring-2 focus:ring-brand focus:border-transparent outline-none"
                    placeholder="••••••••"
                    required
                    disabled={loading || success}
                    minLength={6}
                  />
                </div>
              </div>

              <button
                type="submit"
                disabled={loading || success}
                className="w-full bg-brand hover:opacity-95 disabled:opacity-60 disabled:cursor-not-allowed text-white font-semibold py-3 px-4 rounded-xl transition flex items-center justify-center gap-2"
              >
                {loading ? (
                  <>
                    <span className="h-5 w-5 border-2 border-white/30 border-t-white rounded-full animate-spin" />
                    Creating…
                  </>
                ) : success ? (
                  'Done'
                ) : (
                  'Create account'
                )}
              </button>
            </form>

            <p className="mt-8 text-center text-sm text-gray-600">
              Already have an account?{' '}
              <a href="/login" className="font-semibold text-brand hover:underline">
                Sign in
              </a>
            </p>
          </div>
        </div>
      </div>
    </div>
  )
}

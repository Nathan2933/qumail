import { useEffect } from 'react'
import { useNavigate } from 'react-router-dom'
import { Key, RefreshCw, AlertTriangle } from 'lucide-react'
import BrandNav from '../components/BrandNav'

export default function Security() {
  const navigate = useNavigate()
  useEffect(() => {
    if (!localStorage.getItem('token')) navigate('/login', { replace: true })
  }, [navigate])

  return (
    <div className="min-h-screen flex flex-col bg-canvas">
      <BrandNav variant="app" />

      <main className="flex-1 container mx-auto px-4 py-8 max-w-7xl w-full">
        <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6 sm:p-8 mb-8">
          <h2 className="text-3xl font-bold text-gray-900">Security center</h2>
          <p className="text-gray-600 mt-1">Keys, algorithms, and recommendations</p>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-6 mb-8">
          <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6">
            <h3 className="font-semibold mb-4 flex items-center gap-2 text-gray-900">
              <Key className="h-5 w-5 text-black" strokeWidth={2} />
              Current keypair
            </h3>
            <div className="space-y-4">
              <KeyInfo label="ML-KEM-768 public key" value="a3f2…8d1c" status="active" />
              <KeyInfo label="ML-DSA-65 public key" value="9b4e…2f7a" status="active" />
              <KeyInfo label="ECDH-P384 public key" value="7c1d…6e3b" status="active" />
              <KeyInfo label="ECDSA-P384 public key" value="2a8f…9d4c" status="active" />
              <div className="pt-4 border-t border-gray-100 flex items-center justify-between">
                <span className="text-sm text-gray-500">Next rotation in 23 days</span>
                <button
                  type="button"
                  className="text-sm font-medium text-brand flex items-center gap-1 hover:underline"
                >
                  <RefreshCw className="h-4 w-4 text-black" strokeWidth={2} />
                  Rotate now
                </button>
              </div>
            </div>
          </div>

          <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6">
            <h3 className="font-semibold mb-4 flex items-center gap-2 text-gray-900">
              <AlertTriangle className="h-5 w-5 text-black" strokeWidth={2} />
              Recommendations
            </h3>
            <div className="space-y-3">
              <Recommendation
                title="Enable 2FA"
                description="Add an extra layer of security to your account"
                status="recommended"
              />
              <Recommendation
                title="Backup recovery keys"
                description="Store recovery keys in a secure location"
                status="recommended"
              />
              <Recommendation
                title="Key rotation active"
                description="Automatic key rotation every 30 days"
                status="active"
              />
            </div>
          </div>
        </div>

        <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6">
          <h3 className="font-semibold mb-6 text-gray-900">Active algorithms</h3>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <AlgorithmCard
              name="ML-KEM-768"
              standard="NIST FIPS 203"
              purpose="Key encapsulation"
              security="~192-bit"
              status="healthy"
            />
            <AlgorithmCard
              name="ML-DSA-65"
              standard="NIST FIPS 204"
              purpose="Digital signatures"
              security="~192-bit"
              status="healthy"
            />
            <AlgorithmCard
              name="ECDH-P384"
              standard="NIST SP 800-186"
              purpose="Key exchange (fallback)"
              security="192-bit"
              status="healthy"
            />
            <AlgorithmCard
              name="ECDSA-P384"
              standard="FIPS 186-5"
              purpose="Signatures (fallback)"
              security="192-bit"
              status="healthy"
            />
          </div>
        </div>
      </main>
    </div>
  )
}

function KeyInfo({ label, value, status }: { label: string; value: string; status: string }) {
  return (
    <div>
      <div className="flex items-center justify-between mb-1">
        <span className="text-sm text-gray-600">{label}</span>
        <span className="text-xs font-medium text-emerald-700 bg-emerald-50 px-2 py-0.5 rounded-full">{status}</span>
      </div>
      <code className="text-xs bg-gray-100 text-gray-800 px-2 py-1 rounded-lg block w-fit">{value}</code>
    </div>
  )
}

function Recommendation({
  title,
  description,
  status,
}: {
  title: string
  description: string
  status: string
}) {
  return (
    <div className="p-3 bg-gray-50 rounded-xl border border-gray-100">
      <div className="flex items-center justify-between mb-1">
        <span className="font-medium text-sm text-gray-900">{title}</span>
        <span className="text-xs font-medium text-gray-600 capitalize">{status}</span>
      </div>
      <p className="text-xs text-gray-600">{description}</p>
    </div>
  )
}

function AlgorithmCard({
  name,
  standard,
  purpose,
  security,
  status,
}: {
  name: string
  standard: string
  purpose: string
  security: string
  status: string
}) {
  return (
    <div className="p-4 bg-gray-50 rounded-xl border border-gray-100">
      <div className="flex items-center justify-between mb-3">
        <h4 className="font-semibold text-gray-900">{name}</h4>
        <span className="px-2 py-1 text-xs font-medium bg-emerald-100 text-emerald-900 rounded-full">{status}</span>
      </div>
      <div className="space-y-1 text-sm text-gray-700">
        <div>
          <span className="text-gray-500">Standard:</span> <span className="text-gray-900">{standard}</span>
        </div>
        <div>
          <span className="text-gray-500">Purpose:</span> <span className="text-gray-900">{purpose}</span>
        </div>
        <div>
          <span className="text-gray-500">Security:</span> <span className="text-gray-900">{security}</span>
        </div>
      </div>
    </div>
  )
}

import { Shield, Key, RefreshCw, AlertTriangle } from 'lucide-react'

export default function Security() {
  return (
    <div className="min-h-screen text-white">
      {/* Header */}
      <header className="border-b border-quantum-700/30 bg-gray-900/50 backdrop-blur-sm">
        <div className="container mx-auto px-4 py-4">
          <div className="flex items-center justify-between">
            <div className="flex items-center space-x-3">
              <Shield className="h-8 w-8 text-quantum-400" />
              <h1 className="text-2xl font-bold">QuMail</h1>
            </div>
            <nav className="flex space-x-6">
              <a href="/" className="hover:text-quantum-400 transition">Dashboard</a>
              <a href="/messages" className="hover:text-quantum-400 transition">Messages</a>
              <a href="/security" className="text-quantum-400">Security</a>
            </nav>
          </div>
        </div>
      </header>

      <main className="container mx-auto px-4 py-8">
        <h2 className="text-3xl font-bold mb-8">Security Center</h2>

        {/* Key Management */}
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-8 mb-8">
          <div className="bg-gray-800/30 rounded-lg p-6">
            <h3 className="font-semibold mb-4 flex items-center">
              <Key className="h-5 w-5 mr-2 text-quantum-400" />
              Current Keypair
            </h3>
            <div className="space-y-4">
              <KeyInfo label="ML-KEM-768 Public Key" value="a3f2...8d1c" status="active" />
              <KeyInfo label="ML-DSA-65 Public Key" value="9b4e...2f7a" status="active" />
              <KeyInfo label="ECDH-P384 Public Key" value="7c1d...6e3b" status="active" />
              <KeyInfo label="ECDSA-P384 Public Key" value="2a8f...9d4c" status="active" />
              
              <div className="pt-4 border-t border-gray-700">
                <div className="flex items-center justify-between">
                  <span className="text-sm text-gray-400">Next rotation in 23 days</span>
                  <button className="text-quantum-400 hover:text-quantum-300 text-sm flex items-center">
                    <RefreshCw className="h-4 w-4 mr-1" />
                    Rotate Now
                  </button>
                </div>
              </div>
            </div>
          </div>

          <div className="bg-gray-800/30 rounded-lg p-6">
            <h3 className="font-semibold mb-4 flex items-center">
              <AlertTriangle className="h-5 w-5 mr-2 text-yellow-400" />
              Security Recommendations
            </h3>
            <div className="space-y-3">
              <Recommendation
                title="Enable 2FA"
                description="Add an extra layer of security to your account"
                status="recommended"
              />
              <Recommendation
                title="Backup Recovery Keys"
                description="Store recovery keys in a secure location"
                status="recommended"
              />
              <Recommendation
                title="Key Rotation Active"
                description="Automatic key rotation every 30 days"
                status="active"
              />
            </div>
          </div>
        </div>

        {/* Algorithm Details */}
        <div className="bg-gray-800/30 rounded-lg p-6">
          <h3 className="font-semibold mb-6">Active Cryptographic Algorithms</h3>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
            <AlgorithmCard
              name="ML-KEM-768"
              standard="NIST FIPS 203"
              purpose="Key Encapsulation"
              security="~192-bit security"
              status="healthy"
            />
            <AlgorithmCard
              name="ML-DSA-65"
              standard="NIST FIPS 204"
              purpose="Digital Signatures"
              security="~192-bit security"
              status="healthy"
            />
            <AlgorithmCard
              name="ECDH-P384"
              standard="NIST SP 800-186"
              purpose="Key Exchange (Fallback)"
              security="192-bit security"
              status="healthy"
            />
            <AlgorithmCard
              name="ECDSA-P384"
              standard="FIPS 186-5"
              purpose="Signatures (Fallback)"
              security="192-bit security"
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
        <span className="text-sm text-gray-400">{label}</span>
        <span className="text-xs text-green-400">{status}</span>
      </div>
      <code className="text-xs bg-gray-900/50 px-2 py-1 rounded">{value}</code>
    </div>
  )
}

function Recommendation({ title, description, status }: { title: string; description: string; status: string }) {
  const statusColors = {
    recommended: 'text-yellow-400',
    active: 'text-green-400',
  }

  return (
    <div className="p-3 bg-gray-900/50 rounded-lg">
      <div className="flex items-center justify-between mb-1">
        <span className="font-medium text-sm">{title}</span>
        <span className={`text-xs ${statusColors[status as keyof typeof statusColors]}`}>
          {status}
        </span>
      </div>
      <p className="text-xs text-gray-400">{description}</p>
    </div>
  )
}

function AlgorithmCard({ name, standard, purpose, security, status }: {
  name: string
  standard: string
  purpose: string
  security: string
  status: string
}) {
  return (
    <div className="p-4 bg-gray-900/50 rounded-lg border border-gray-700">
      <div className="flex items-center justify-between mb-3">
        <h4 className="font-semibold">{name}</h4>
        <span className="px-2 py-1 text-xs bg-green-500/20 text-green-400 rounded-full">
          {status}
        </span>
      </div>
      <div className="space-y-2 text-sm">
        <div>
          <span className="text-gray-400">Standard:</span>
          <span className="ml-2 text-white">{standard}</span>
        </div>
        <div>
          <span className="text-gray-400">Purpose:</span>
          <span className="ml-2 text-white">{purpose}</span>
        </div>
        <div>
          <span className="text-gray-400">Security:</span>
          <span className="ml-2 text-white">{security}</span>
        </div>
      </div>
    </div>
  )
}









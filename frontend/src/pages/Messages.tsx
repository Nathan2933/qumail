import { Send, Clock, Shield } from 'lucide-react'

export default function Messages() {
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
              <a href="/messages" className="text-quantum-400">Messages</a>
              <a href="/security" className="hover:text-quantum-400 transition">Security</a>
            </nav>
          </div>
        </div>
      </header>

      <main className="container mx-auto px-4 py-8">
        <h2 className="text-3xl font-bold mb-8">Messages</h2>

        <div className="grid grid-cols-1 lg:grid-cols-3 gap-8">
          {/* Message List */}
          <div className="lg:col-span-1 bg-gray-800/30 rounded-lg p-4">
            <h3 className="font-semibold mb-4">Inbox</h3>
            <div className="space-y-2">
              <MessagePreview
                sender="alice@example.com"
                preview="Welcome to QuMail!"
                time="5m ago"
                locked={false}
              />
              <MessagePreview
                sender="bob@example.com"
                preview="Time-locked message"
                time="Unlocks in 2h"
                locked={true}
              />
            </div>
          </div>

          {/* Message Content & Compose */}
          <div className="lg:col-span-2 space-y-6">
            {/* Compose */}
            <div className="bg-gray-800/30 rounded-lg p-6">
              <h3 className="font-semibold mb-4 flex items-center">
                <Send className="h-5 w-5 mr-2" />
                Compose Message
              </h3>
              <form className="space-y-4">
                <div>
                  <label className="block text-sm text-gray-300 mb-2">Recipient</label>
                  <input
                    type="email"
                    className="w-full px-4 py-2 bg-gray-900 border border-gray-700 rounded-lg focus:ring-2 focus:ring-quantum-500 text-white"
                    placeholder="recipient@example.com"
                  />
                </div>
                <div>
                  <label className="block text-sm text-gray-300 mb-2">Message</label>
                  <textarea
                    className="w-full px-4 py-2 bg-gray-900 border border-gray-700 rounded-lg focus:ring-2 focus:ring-quantum-500 text-white h-32"
                    placeholder="Your quantum-safe message..."
                  />
                </div>
                <div className="flex items-center space-x-4">
                  <label className="flex items-center space-x-2 text-sm">
                    <input type="checkbox" className="rounded" />
                    <Clock className="h-4 w-4" />
                    <span>Time-lock this message</span>
                  </label>
                </div>
                <button
                  type="submit"
                  className="w-full bg-quantum-600 hover:bg-quantum-700 text-white font-medium py-2 px-4 rounded-lg transition flex items-center justify-center"
                >
                  <Send className="h-4 w-4 mr-2" />
                  Send Encrypted Message
                </button>
              </form>
            </div>

            {/* Security Info */}
            <div className="bg-gradient-to-r from-quantum-600/20 to-purple-600/20 border border-quantum-500/30 rounded-lg p-4">
              <div className="flex items-start space-x-3">
                <Shield className="h-5 w-5 text-quantum-400 mt-0.5" />
                <div className="text-sm">
                  <p className="font-medium mb-1">Hybrid Encryption Active</p>
                  <p className="text-gray-300">
                    Your messages are protected with ML-KEM-768 + ECDH-P384 and signed with ML-DSA-65 + ECDSA-P384
                  </p>
                </div>
              </div>
            </div>
          </div>
        </div>
      </main>
    </div>
  )
}

interface MessagePreviewProps {
  sender: string
  preview: string
  time: string
  locked: boolean
}

function MessagePreview({ sender, preview, time, locked }: MessagePreviewProps) {
  return (
    <div className="p-3 bg-gray-900/50 rounded-lg hover:bg-gray-900/70 cursor-pointer transition">
      <div className="flex items-center justify-between mb-1">
        <span className="font-medium text-sm">{sender}</span>
        {locked && <Clock className="h-4 w-4 text-yellow-400" />}
      </div>
      <p className="text-sm text-gray-400 truncate">{preview}</p>
      <span className="text-xs text-gray-500">{time}</span>
    </div>
  )
}









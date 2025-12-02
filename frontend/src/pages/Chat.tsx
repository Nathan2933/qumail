import { useEffect, useState } from 'react'
import { Shield, Send, Users, Clock, Check, CheckCheck, AlertCircle } from 'lucide-react'
import { useNavigate } from 'react-router-dom'

interface User {
  id: string
  username: string
  email: string
  created_at: string
}

interface Message {
  id: string
  sender_id: string
  sender_username: string
  recipient_id: string
  recipient_username: string
  message: string
  is_time_locked: boolean
  unlock_time: string | null
  created_at: string
  status: 'sent' | 'delivered' | 'read'
  crypto_mode: string
}

export default function Chat() {
  const [users, setUsers] = useState<User[]>([])
  const [selectedUser, setSelectedUser] = useState<User | null>(null)
  const [messages, setMessages] = useState<Message[]>([])
  const [newMessage, setNewMessage] = useState('')
  const [currentUser, setCurrentUser] = useState<any>(null)
  const [timeLock, setTimeLock] = useState(false)
  const [sending, setSending] = useState(false)
  const [successMessage, setSuccessMessage] = useState('')
  const [error, setError] = useState('')
  const navigate = useNavigate()

  useEffect(() => {
    // Check if user is logged in
    const userStr = localStorage.getItem('user')
    const token = localStorage.getItem('token')
    if (!userStr || !token) {
      navigate('/login')
      return
    }
    const user = JSON.parse(userStr)
    setCurrentUser(user)

    // Fetch users
    fetchUsers()
    
    // Poll for messages every 3 seconds
    const interval = setInterval(() => {
      if (selectedUser) {
        fetchMessages(user.id)
      }
    }, 3000)
    
    return () => clearInterval(interval)
  }, [navigate, selectedUser])

  useEffect(() => {
    if (currentUser && selectedUser) {
      fetchMessages(currentUser.id)
    }
  }, [currentUser, selectedUser])

  const fetchUsers = async () => {
    try {
      const response = await fetch('/api/users')
      if (response.ok) {
        const data = await response.json()
        setUsers(data)
      }
    } catch (error) {
      console.error('Failed to fetch users:', error)
      setError('Failed to load users')
    }
  }

  const fetchMessages = async (userId: string) => {
    try {
      const response = await fetch(`/api/messages/${userId}`)
      if (response.ok) {
        const data = await response.json()
        // Filter messages for selected conversation
        if (selectedUser) {
          const filtered = data.filter((msg: Message) => 
            (msg.sender_id === userId && msg.recipient_id === selectedUser.id) ||
            (msg.sender_id === selectedUser.id && msg.recipient_id === userId)
          )
          setMessages(filtered)
        }
      }
    } catch (error) {
      console.error('Failed to fetch messages:', error)
    }
  }

  const handleSendMessage = async () => {
    if (!newMessage.trim() || !selectedUser || !currentUser) return

    setSending(true)
    setSuccessMessage('')
    setError('')

    try {
      const response = await fetch('/api/messages', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': `Bearer ${localStorage.getItem('token')}`
        },
        body: JSON.stringify({
          sender_email: currentUser.email,
          recipient_email: selectedUser.email,
          message: newMessage,
          time_lock: timeLock ? new Date(Date.now() + 3600000).toISOString() : null
        })
      })

      const data = await response.json()

      if (response.ok) {
        setNewMessage('')
        setSuccessMessage(`✅ Message sent to ${selectedUser.username}! ${timeLock ? '⏰ Time-locked' : '🔐 Encrypted with PQC'}`)
        setTimeout(() => setSuccessMessage(''), 3000)
        
        // Refresh messages
        fetchMessages(currentUser.id)
      } else {
        setError(data.message || 'Failed to send message')
      }
    } catch (error) {
      setError('Network error. Check backend connection.')
    } finally {
      setSending(false)
    }
  }

  const handleLogout = () => {
    localStorage.removeItem('token')
    localStorage.removeItem('user')
    navigate('/login')
  }

  const getStatusIcon = (msg: Message) => {
    if (msg.sender_id !== currentUser?.id) return null
    
    switch (msg.status) {
      case 'sent':
        return <Check className="h-3 w-3 text-gray-400" />
      case 'delivered':
        return <CheckCheck className="h-3 w-3 text-gray-400" />
      case 'read':
        return <CheckCheck className="h-3 w-3 text-quantum-400" />
      default:
        return null
    }
  }

  return (
    <div className="min-h-screen text-white">
      {/* Header */}
      <header className="border-b border-quantum-700/30 bg-gray-900/50 backdrop-blur-sm">
        <div className="container mx-auto px-4 py-4">
          <div className="flex items-center justify-between">
            <div className="flex items-center space-x-3">
              <Shield className="h-8 w-8 text-quantum-400" />
              <h1 className="text-2xl font-bold">QuMail</h1>
              <span className="px-2 py-1 text-xs bg-quantum-500/20 text-quantum-300 rounded-full">
                Quantum-Safe
              </span>
            </div>
            <div className="flex items-center space-x-6">
              <span className="text-sm text-gray-400">
                👤 {currentUser?.username || 'User'}
              </span>
              <button
                onClick={handleLogout}
                className="px-4 py-2 text-sm bg-red-500/20 hover:bg-red-500/30 text-red-400 rounded-lg transition"
              >
                Logout
              </button>
            </div>
          </div>
        </div>
      </header>

      <div className="container mx-auto px-4 py-6">
        <div className="grid grid-cols-1 lg:grid-cols-4 gap-6" style={{height: 'calc(100vh - 200px)'}}>
          {/* Users List */}
          <div className="lg:col-span-1 bg-gray-800/30 rounded-lg p-4 overflow-y-auto">
            <div className="flex items-center mb-4">
              <Users className="h-5 w-5 text-quantum-400 mr-2" />
              <h3 className="font-semibold">Users ({users.length})</h3>
            </div>
            <div className="space-y-2">
              {users.map((user) => (
                <button
                  key={user.id}
                  onClick={() => {
                    if (user.id !== currentUser?.id) {
                      setSelectedUser(user)
                      fetchMessages(currentUser.id)
                    }
                  }}
                  className={`w-full p-3 rounded-lg text-left transition ${
                    selectedUser?.id === user.id
                      ? 'bg-quantum-600 ring-2 ring-quantum-400'
                      : user.id === currentUser?.id
                      ? 'bg-gray-900/30 opacity-60 cursor-not-allowed'
                      : 'bg-gray-900/50 hover:bg-gray-900/70'
                  }`}
                  disabled={user.id === currentUser?.id}
                >
                  <div className="flex items-center justify-between">
                    <div>
                      <div className="font-medium">{user.username}</div>
                      <div className="text-xs text-gray-400 truncate">{user.email}</div>
                    </div>
                    {user.id === currentUser?.id && (
                      <span className="text-xs text-quantum-400">You</span>
                    )}
                  </div>
                </button>
              ))}
              {users.length === 0 && (
                <div className="text-center text-gray-500 py-8">
                  <p className="text-sm">No users found</p>
                  <p className="text-xs mt-2">Register more accounts!</p>
                </div>
              )}
            </div>
          </div>

          {/* Chat Area */}
          <div className="lg:col-span-3 bg-gray-800/30 rounded-lg flex flex-col">
            {selectedUser ? (
              <>
                {/* Chat Header */}
                <div className="p-4 border-b border-gray-700">
                  <div className="flex items-center justify-between">
                    <div>
                      <h2 className="font-semibold text-lg">{selectedUser.username}</h2>
                      <p className="text-sm text-gray-400">{selectedUser.email}</p>
                    </div>
                    <div className="flex items-center space-x-2">
                      <div className="text-xs bg-green-500/20 text-green-400 px-3 py-1 rounded-full flex items-center space-x-1">
                        <Shield className="h-3 w-3" />
                        <span>PQC Encrypted</span>
                      </div>
                    </div>
                  </div>
                </div>

                {/* Success/Error Messages */}
                {successMessage && (
                  <div className="mx-4 mt-4 p-3 bg-green-500/20 border border-green-500/50 rounded-lg text-green-400 text-sm flex items-center space-x-2">
                    <Check className="h-4 w-4" />
                    <span>{successMessage}</span>
                  </div>
                )}
                {error && (
                  <div className="mx-4 mt-4 p-3 bg-red-500/20 border border-red-500/50 rounded-lg text-red-400 text-sm flex items-center space-x-2">
                    <AlertCircle className="h-4 w-4" />
                    <span>{error}</span>
                  </div>
                )}

                {/* Messages */}
                <div className="flex-1 overflow-y-auto p-4 space-y-4">
                  {messages.length === 0 ? (
                    <div className="text-center text-gray-500 py-12">
                      <Shield className="h-12 w-12 mx-auto mb-4 opacity-50" />
                      <p className="text-lg">No messages yet</p>
                      <p className="text-sm mt-2">Start a secure conversation with {selectedUser.username}!</p>
                      <div className="mt-4 space-y-2 text-xs">
                        <div className="bg-quantum-500/20 text-quantum-300 inline-block px-4 py-2 rounded-lg">
                          🔐 Encrypted with ML-KEM-768
                        </div>
                        <div className="bg-purple-500/20 text-purple-300 inline-block px-4 py-2 rounded-lg ml-2">
                          ✍️ Signed with ML-DSA-65
                        </div>
                      </div>
                    </div>
                  ) : (
                    messages.map((msg) => {
                      const isSender = msg.sender_id === currentUser?.id
                      return (
                        <div
                          key={msg.id}
                          className={`flex ${isSender ? 'justify-end' : 'justify-start'}`}
                        >
                          <div
                            className={`max-w-xs lg:max-w-md px-4 py-3 rounded-lg ${
                              isSender
                                ? 'bg-quantum-600 text-white'
                                : 'bg-gray-700 text-gray-100'
                            }`}
                          >
                            {!isSender && (
                              <div className="text-xs text-gray-400 mb-1">{msg.sender_username}</div>
                            )}
                            <div className="text-sm break-words">{msg.message}</div>
                            <div className="flex items-center justify-between mt-2 text-xs opacity-80">
                              <div className="flex items-center space-x-2">
                                <span>{new Date(msg.created_at).toLocaleTimeString()}</span>
                                <span className={`px-2 py-0.5 rounded text-[10px] font-semibold ${
                                  msg.crypto_mode === 'PostQuantum' ? 'bg-green-600 text-white' :
                                  msg.crypto_mode === 'Classical' ? 'bg-yellow-600 text-white' :
                                  'bg-blue-600 text-white'
                                }`}>
                                  {msg.crypto_mode === 'PostQuantum' ? '🛡️ PQC' :
                                   msg.crypto_mode === 'Classical' ? '🔒 Classical' :
                                   '⚡ Hybrid'}
                                </span>
                              </div>
                              <div className="flex items-center space-x-1">
                                {msg.is_time_locked && (
                                  <Clock className="h-3 w-3 text-yellow-400" />
                                )}
                                {getStatusIcon(msg)}
                              </div>
                            </div>
                            {isSender && (
                              <div className="text-xs opacity-60 mt-1">
                                {msg.status === 'sent' && '✓ Sent'}
                                {msg.status === 'delivered' && '✓✓ Delivered'}
                                {msg.status === 'read' && '✓✓ Read'}
                              </div>
                            )}
                          </div>
                        </div>
                      )
                    })
                  )}
                </div>

                {/* Message Input */}
                <div className="p-4 border-t border-gray-700">
                  <div className="flex items-center space-x-3 mb-3">
                    <label className="flex items-center space-x-2 text-sm cursor-pointer">
                      <input
                        type="checkbox"
                        checked={timeLock}
                        onChange={(e) => setTimeLock(e.target.checked)}
                        className="rounded border-gray-600 text-quantum-500 focus:ring-quantum-500"
                      />
                      <Clock className="h-4 w-4 text-yellow-400" />
                      <span className="text-gray-300">Time-lock (1 hour)</span>
                    </label>
                    <div className="text-xs text-gray-500">
                      🔐 ML-KEM-768 + ML-DSA-65
                    </div>
                  </div>
                  <div className="flex space-x-2">
                    <input
                      type="text"
                      value={newMessage}
                      onChange={(e) => setNewMessage(e.target.value)}
                      onKeyPress={(e) => e.key === 'Enter' && !e.shiftKey && handleSendMessage()}
                      placeholder={`Send quantum-safe message to ${selectedUser.username}...`}
                      className="flex-1 px-4 py-3 bg-gray-900 border border-gray-700 rounded-lg focus:ring-2 focus:ring-quantum-500 focus:border-transparent text-white placeholder-gray-500"
                      disabled={sending}
                    />
                    <button
                      onClick={handleSendMessage}
                      disabled={!newMessage.trim() || sending}
                      className="px-6 py-3 bg-quantum-600 hover:bg-quantum-700 disabled:bg-gray-600 disabled:cursor-not-allowed rounded-lg transition flex items-center space-x-2 font-medium"
                    >
                      <Send className="h-4 w-4" />
                      <span>{sending ? 'Encrypting...' : 'Send'}</span>
                    </button>
                  </div>
                  <div className="mt-2 text-xs text-gray-500 flex items-center space-x-4">
                    <span>🔐 End-to-end encrypted</span>
                    <span>✍️ Digitally signed</span>
                    <span>🛡️ Hybrid PQC + Classical</span>
                  </div>
                </div>
              </>
            ) : (
              <div className="flex-1 flex items-center justify-center text-gray-500">
                <div className="text-center">
                  <Users className="h-16 w-16 mx-auto mb-4 opacity-50" />
                  <p className="text-lg mb-2">Select a user to start messaging</p>
                  <p className="text-sm text-gray-400">Choose from the list on the left →</p>
                  <div className="mt-6 text-xs bg-quantum-500/20 text-quantum-300 inline-block px-4 py-2 rounded-lg">
                    All messages are encrypted with ML-KEM-768
                  </div>
                </div>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  )
}

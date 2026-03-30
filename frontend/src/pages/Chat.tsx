import { useEffect, useState } from 'react'
import { Shield, Send, Users, AlertCircle } from 'lucide-react'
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
  const [sending, setSending] = useState(false)
  const navigate = useNavigate()

  const [sendMode, setSendMode] = useState<'Classical' | 'PQC'>('PQC')
  const [attackingMsgId, setAttackingMsgId] = useState<string | null>(null)
  const [attackProgress, setAttackProgress] = useState(0)
  const [attackStatus, setAttackStatus] = useState('')
  const [scrambledText, setScrambledText] = useState('')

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

    fetchUsers()
    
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
    }
  }

  const fetchMessages = async (userId: string) => {
    try {
      const response = await fetch(`/api/messages/${userId}`)
      if (response.ok) {
        const data = await response.json()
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

    // Prepend a tag so the frontend knows what mode it was sent in (purely for the demo)
    const taggedMessage = `[${sendMode}]${newMessage}`;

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
          message: taggedMessage,
          time_lock: null
        })
      })

      const data = await response.json()

      if (response.ok) {
        setNewMessage('')
        fetchMessages(currentUser.id)
      } else {
        console.error(data.message || 'Failed to send message')
      }
    } catch (e) {
      console.error('Network error. Check backend connection.', e)
    } finally {
      setSending(false)
    }
  }

  const startAttack = (msgId: string, isClassical: boolean, realContent: string) => {
    setAttackingMsgId(msgId);
    setAttackProgress(0);
    setAttackStatus('Allocating Qubits...');
    
    // Initial random scramble
    setScrambledText(Math.random().toString(36).substring(2, 32).toUpperCase());

    let prog = 0;
    
    setTimeout(() => {
        setAttackStatus('Attacking Encryption...');
        const interval = setInterval(() => {
            if (isClassical) {
                prog += 2.0; // Fast Hack
                if (prog >= 100) {
                    clearInterval(interval);
                    setAttackProgress(100);
                    setAttackStatus('COMPROMISED');
                    setScrambledText(realContent);
                } else {
                    setAttackProgress(prog);
                    setScrambledText(Math.random().toString(36).substring(2, 32).toUpperCase());
                }
            } else {
                prog += 0.05; // Slow Hack (Stalls)
                if (prog >= 5) {
                    clearInterval(interval);
                    setAttackProgress(5);
                    setAttackStatus('SECURE: >340 Trillion Years');
                } else {
                    setAttackProgress(prog);
                    setScrambledText(Math.random().toString(36).substring(2, 32).toUpperCase());
                }
            }
        }, 50);
    }, 1000);
  }

  const handleLogout = () => {
    localStorage.removeItem('token')
    localStorage.removeItem('user')
    navigate('/login')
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
            </div>
          </div>

          {/* Chat Area */}
          <div className="lg:col-span-3 bg-gray-800/30 rounded-lg flex flex-col">
            {selectedUser ? (
              <>
                <div className="p-4 border-b border-gray-700">
                  <div className="flex items-center justify-between">
                    <div>
                      <h2 className="font-semibold text-lg">{selectedUser.username}</h2>
                      <p className="text-sm text-gray-400">{selectedUser.email}</p>
                    </div>
                  </div>
                </div>

                <div className="flex-1 overflow-y-auto p-4 space-y-4">
                  {messages.length === 0 ? (
                    <div className="text-center text-gray-500 py-12">
                      <Shield className="h-12 w-12 mx-auto mb-4 opacity-50" />
                      <p className="text-lg">No messages yet</p>
                    </div>
                  ) : (
                    messages.map((msg) => {
                      const isSender = msg.sender_id === currentUser?.id
                      
                      // Extract our special frontend tag
                      const isClassicalTag = msg.message.startsWith('[Classical]');
                      const rawContent = msg.message.replace('[Classical]', '').replace('[PQC]', '');
                      const displayMode = isClassicalTag ? 'Classical' : 'PQC';

                      const isAttacking = attackingMsgId === msg.id;

                      return (
                        <div key={msg.id} className={`flex ${isSender ? 'justify-end' : 'justify-start'}`}>
                          <div className={`max-w-xs lg:max-w-md px-4 py-3 rounded-lg ${isSender ? 'bg-quantum-900 border border-quantum-700' : 'bg-gray-800 border border-gray-700'}`}>
                            {/* Message Header */}
                            <div className="flex justify-between items-center mb-2 border-b border-gray-600/50 pb-1">
                                <span className={`text-[10px] font-bold px-2 py-0.5 rounded uppercase ${displayMode === 'Classical' ? 'bg-orange-500/20 text-orange-400' : 'bg-green-500/20 text-green-400'}`}>
                                    {displayMode === 'Classical' ? 'Legacy (RSA/ECC)' : 'Quantum-Safe (ML-KEM)'}
                                </span>
                                <button 
                                    onClick={() => startAttack(msg.id, displayMode === 'Classical', rawContent)}
                                    className="text-[10px] bg-red-500/20 hover:bg-red-500/40 text-red-400 px-2 py-0.5 rounded flex items-center transition"
                                >
                                    <AlertCircle className="w-3 h-3 mr-1" />
                                    Simulate Attack
                                </button>
                            </div>

                            {/* Message Content */}
                            {isAttacking ? (
                                <div className="bg-black/40 p-3 rounded font-mono text-sm border border-red-500/30">
                                    <div className="text-xs text-red-400 mb-1">{attackStatus}</div>
                                    <div className="break-all text-xs text-quantum-300 mb-2">{scrambledText}</div>
                                    <div className="w-full bg-gray-900 h-1.5 rounded-full overflow-hidden">
                                        <div className={`h-full ${attackProgress === 100 ? 'bg-red-500' : 'bg-quantum-500'}`} style={{ width: `${attackProgress}%` }}></div>
                                    </div>
                                </div>
                            ) : (
                                <div className="text-sm break-words py-1 text-gray-100">{rawContent}</div>
                            )}

                          </div>
                        </div>
                      )
                    })
                  )}
                </div>

                {/* Message Input */}
                <div className="p-4 border-t border-gray-700 bg-gray-900/40">
                  <div className="flex items-center space-x-4 mb-3">
                    <span className="text-xs text-gray-400 uppercase tracking-widest font-bold">Simulate Encryption Mode:</span>
                    <button 
                        onClick={() => setSendMode('Classical')}
                        className={`text-xs px-3 py-1 rounded-full border transition ${sendMode === 'Classical' ? 'bg-orange-500/20 border-orange-500 text-orange-400' : 'bg-transparent border-gray-600 text-gray-500 hover:border-gray-400'}`}
                    >
                        Legacy System (Classical Key)
                    </button>
                    <button 
                        onClick={() => setSendMode('PQC')}
                        className={`text-xs px-3 py-1 rounded-full border transition ${sendMode === 'PQC' ? 'bg-green-500/20 border-green-500 text-green-400' : 'bg-transparent border-gray-600 text-gray-500 hover:border-gray-400'}`}
                    >
                        Maximum Security (ML-KEM-768)
                    </button>
                  </div>
                  <div className="flex space-x-2">
                    <input
                      type="text"
                      value={newMessage}
                      onChange={(e) => setNewMessage(e.target.value)}
                      onKeyPress={(e) => e.key === 'Enter' && handleSendMessage()}
                      placeholder="Type your message..."
                      className="flex-1 px-4 py-3 bg-gray-800 border border-gray-700 rounded-lg focus:ring-2 focus:ring-quantum-500 text-white"
                      disabled={sending}
                    />
                    <button
                      onClick={handleSendMessage}
                      disabled={!newMessage.trim() || sending}
                      className="px-6 py-3 bg-quantum-600 hover:bg-quantum-500 disabled:bg-gray-700 rounded-lg flex items-center space-x-2"
                    >
                      <Send className="h-4 w-4" />
                      <span>Send</span>
                    </button>
                  </div>
                </div>
              </>
            ) : (
              <div className="flex-1 flex items-center justify-center text-gray-500">
                <p>Select a user to start</p>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  )
}

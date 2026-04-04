import { useEffect, useState } from 'react'
import { Shield, Send, Users, AlertCircle } from 'lucide-react'
import { useNavigate } from 'react-router-dom'
import BrandNav from '../components/BrandNav'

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

  return (
    <div className="min-h-screen flex flex-col bg-canvas text-gray-900">
      <BrandNav variant="app" userName={currentUser?.username} />

      <div className="flex-1 container mx-auto px-4 py-6 min-h-0">
        <div className="grid grid-cols-1 lg:grid-cols-4 gap-6 h-[calc(100vh-5.5rem-3rem)] min-h-[420px]">
          <aside className="lg:col-span-1 bg-white rounded-2xl shadow-lg border border-black/5 p-4 overflow-y-auto flex flex-col">
            <div className="flex items-center gap-2 mb-4 text-gray-900">
              <Users className="h-5 w-5 text-black shrink-0" strokeWidth={2} />
              <h3 className="font-semibold">Users ({users.length})</h3>
            </div>
            <div className="space-y-2 flex-1">
              {users.map((user) => (
                <button
                  key={user.id}
                  type="button"
                  onClick={() => {
                    if (user.id !== currentUser?.id) {
                      setSelectedUser(user)
                      fetchMessages(currentUser.id)
                    }
                  }}
                  className={`w-full p-3 rounded-xl text-left transition border ${
                    selectedUser?.id === user.id
                      ? 'bg-brand/10 border-brand ring-2 ring-brand/30'
                      : user.id === currentUser?.id
                        ? 'bg-gray-50 opacity-60 cursor-not-allowed border-gray-100'
                        : 'bg-gray-50 hover:bg-gray-100 border-gray-100'
                  }`}
                  disabled={user.id === currentUser?.id}
                >
                  <div className="flex items-center justify-between gap-2">
                    <div className="min-w-0">
                      <div className="font-medium text-gray-900 truncate">{user.username}</div>
                      <div className="text-xs text-gray-500 truncate">{user.email}</div>
                    </div>
                    {user.id === currentUser?.id && (
                      <span className="text-xs font-medium text-brand shrink-0">You</span>
                    )}
                  </div>
                </button>
              ))}
            </div>
          </aside>

          <section className="lg:col-span-3 bg-white rounded-2xl shadow-lg border border-black/5 flex flex-col min-h-0 overflow-hidden">
            {selectedUser ? (
              <>
                <div className="p-4 border-b border-gray-100 shrink-0">
                  <h2 className="font-semibold text-lg text-gray-900">{selectedUser.username}</h2>
                  <p className="text-sm text-gray-500">{selectedUser.email}</p>
                </div>

                <div className="flex-1 min-h-0 overflow-y-auto p-4 space-y-4 bg-gray-50/90">
                  {messages.length === 0 ? (
                    <div className="text-center text-gray-500 py-12">
                      <Shield className="h-12 w-12 mx-auto mb-4 text-black/25" strokeWidth={1.5} />
                      <p className="text-lg font-medium text-gray-600">No messages yet</p>
                    </div>
                  ) : (
                    messages.map((msg) => {
                      const isSender = msg.sender_id === currentUser?.id
                      const isClassicalTag = msg.message.startsWith('[Classical]')
                      const rawContent = msg.message.replace('[Classical]', '').replace('[PQC]', '')
                      const displayMode = isClassicalTag ? 'Classical' : 'PQC'
                      const isAttacking = attackingMsgId === msg.id

                      return (
                        <div key={msg.id} className={`flex ${isSender ? 'justify-end' : 'justify-start'}`}>
                          <div
                            className={`max-w-xs lg:max-w-md px-4 py-3 rounded-xl shadow-sm border ${
                              isSender
                                ? 'bg-brand/10 border-brand/25 text-gray-900'
                                : 'bg-white border-gray-200 text-gray-900'
                            }`}
                          >
                            <div className="flex justify-between items-center gap-2 mb-2 border-b border-gray-200/80 pb-2">
                              <span
                                className={`text-[10px] font-bold px-2 py-0.5 rounded uppercase ${
                                  displayMode === 'Classical'
                                    ? 'bg-amber-100 text-amber-900'
                                    : 'bg-emerald-100 text-emerald-900'
                                }`}
                              >
                                {displayMode === 'Classical' ? 'Legacy (RSA/ECC)' : 'Quantum-Safe (ML-KEM)'}
                              </span>
                              <button
                                type="button"
                                onClick={() => startAttack(msg.id, displayMode === 'Classical', rawContent)}
                                className="text-[10px] font-semibold text-gray-700 hover:bg-gray-100 px-2 py-1 rounded-lg flex items-center gap-1 border border-gray-200"
                              >
                                <AlertCircle className="w-3.5 h-3.5 text-black" strokeWidth={2} />
                                Simulate attack
                              </button>
                            </div>

                            {isAttacking ? (
                              <div className="bg-gray-100 p-3 rounded-lg font-mono text-sm border border-gray-200">
                                <div className="text-xs text-red-700 font-medium mb-1">{attackStatus}</div>
                                <div className="break-all text-xs text-gray-800 mb-2">{scrambledText}</div>
                                <div className="w-full bg-white h-1.5 rounded-full overflow-hidden border border-gray-200">
                                  <div
                                    className={`h-full ${attackProgress === 100 ? 'bg-red-500' : 'bg-brand'}`}
                                    style={{ width: `${attackProgress}%` }}
                                  />
                                </div>
                              </div>
                            ) : (
                              <div className="text-sm break-words py-1 text-gray-900">{rawContent}</div>
                            )}
                          </div>
                        </div>
                      )
                    })
                  )}
                </div>

                <div className="p-4 border-t border-gray-100 bg-white shrink-0">
                  <div className="flex flex-wrap items-center gap-2 mb-3">
                    <span className="text-xs font-bold text-gray-500 uppercase tracking-wide">Encryption mode</span>
                    <button
                      type="button"
                      onClick={() => setSendMode('Classical')}
                      className={`text-xs px-3 py-1.5 rounded-full border font-medium transition ${
                        sendMode === 'Classical'
                          ? 'border-amber-600 bg-amber-50 text-amber-900'
                          : 'border-gray-200 text-gray-600 hover:border-gray-300'
                      }`}
                    >
                      Classical
                    </button>
                    <button
                      type="button"
                      onClick={() => setSendMode('PQC')}
                      className={`text-xs px-3 py-1.5 rounded-full border font-medium transition ${
                        sendMode === 'PQC'
                          ? 'border-brand bg-brand/10 text-gray-900'
                          : 'border-gray-200 text-gray-600 hover:border-gray-300'
                      }`}
                    >
                      ML-KEM-768
                    </button>
                  </div>
                  <div className="flex gap-2">
                    <input
                      type="text"
                      value={newMessage}
                      onChange={(e) => setNewMessage(e.target.value)}
                      onKeyDown={(e) => e.key === 'Enter' && handleSendMessage()}
                      placeholder="Type your message…"
                      className="flex-1 px-4 py-3 rounded-xl border border-gray-200 bg-gray-50 text-gray-900 placeholder:text-gray-400 focus:ring-2 focus:ring-brand focus:border-transparent outline-none"
                      disabled={sending}
                    />
                    <button
                      type="button"
                      onClick={handleSendMessage}
                      disabled={!newMessage.trim() || sending}
                      className="px-5 py-3 bg-brand hover:opacity-95 disabled:opacity-50 text-white rounded-xl flex items-center gap-2 font-semibold shrink-0"
                    >
                      <Send className="h-4 w-4" strokeWidth={2} />
                      Send
                    </button>
                  </div>
                </div>
              </>
            ) : (
              <div className="flex-1 flex flex-col items-center justify-center text-gray-500 p-8 bg-gray-50/50">
                <Shield className="h-14 w-14 text-black/20 mb-3" strokeWidth={1.5} />
                <p className="font-medium text-gray-600">Select a user to start chatting</p>
              </div>
            )}
          </section>
        </div>
      </div>
    </div>
  )
}

import { useEffect, useState, useRef, useCallback, useMemo } from 'react'
import {
  Shield,
  Send,
  Users,
  Bell,
  Search,
  Sparkles,
  Microscope,
} from 'lucide-react'
import { useNavigate } from 'react-router-dom'
import BrandNav from '../components/BrandNav'
import MessageInspector from '../components/MessageInspector'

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

type AppNotification = {
  id: string
  title: string
  body: string
  createdAt: number
  read: boolean
}

function stripModeTag(raw: string) {
  return raw.replace(/^\[(Classical|PQC)\]/, '')
}

function modeFromMessage(raw: string) {
  return raw.startsWith('[Classical]') ? 'Classical' : 'PQC'
}

export default function Chat() {
  const [users, setUsers] = useState<User[]>([])
  const [userSearch, setUserSearch] = useState('')
  const [selectedUser, setSelectedUser] = useState<User | null>(null)
  const [allMessages, setAllMessages] = useState<Message[]>([])
  /** Incoming message ids we treat as read per peer (open thread marks that peer's incoming as read). */
  const [seenIncomingByPeer, setSeenIncomingByPeer] = useState<Record<string, string[]>>({})
  const [newMessage, setNewMessage] = useState('')
  const [currentUser, setCurrentUser] = useState<{ id: string; username: string; email: string } | null>(null)
  const [sending, setSending] = useState(false)
  const [inspectingId, setInspectingId] = useState<string | null>(null)
  const navigate = useNavigate()

  const [sendMode, setSendMode] = useState<'Classical' | 'PQC'>('PQC')
  const [notifications, setNotifications] = useState<AppNotification[]>([])
  const [notifOpen, setNotifOpen] = useState(false)
  const notifPanelRef = useRef<HTMLDivElement>(null)

  const prevAllMessagesRef = useRef<Message[]>([])

  const addNotification = useCallback((n: Omit<AppNotification, 'read' | 'createdAt'> & { read?: boolean }) => {
    setNotifications((prev) => {
      if (prev.some((p) => p.id === n.id)) return prev
      const item: AppNotification = {
        ...n,
        read: n.read ?? false,
        createdAt: Date.now(),
      }
      return [item, ...prev].slice(0, 25)
    })
  }, [])

  useEffect(() => {
    const userStr = localStorage.getItem('user')
    const token = localStorage.getItem('token')
    if (!userStr || !token) {
      navigate('/login')
      return
    }
    const user = JSON.parse(userStr)
    setCurrentUser(user)
    fetchUsers()
    addNotification({
      id: 'welcome-session',
      title: 'Connected',
      body: 'You are signed in to QuMail. Select someone to start a conversation.',
      read: true,
    })
  }, [navigate, addNotification])

  const fetchInbox = useCallback(async () => {
    const uid = currentUser?.id
    if (!uid) return
    try {
      const response = await fetch(`/api/v1/messages/${uid}`)
      if (response.ok) {
        const data = await response.json()
        setAllMessages(data)
      }
    } catch (error) {
      console.error('Failed to fetch messages:', error)
    }
  }, [currentUser?.id])

  useEffect(() => {
    if (!currentUser) return
    fetchInbox()
    const interval = setInterval(fetchInbox, 3000)
    return () => clearInterval(interval)
  }, [currentUser, fetchInbox])

  const threadMessages = useMemo(() => {
    if (!selectedUser || !currentUser) return []
    const uid = currentUser.id
    const pid = selectedUser.id
    return allMessages
      .filter(
        (msg) =>
          (msg.sender_id === uid && msg.recipient_id === pid) ||
          (msg.sender_id === pid && msg.recipient_id === uid)
      )
      .sort((a, b) => new Date(a.created_at).getTime() - new Date(b.created_at).getTime())
  }, [allMessages, selectedUser?.id, currentUser?.id])

  useEffect(() => {
    if (!selectedUser || !currentUser) return
    const incomingIds = allMessages
      .filter((m) => m.sender_id === selectedUser.id && m.recipient_id === currentUser.id)
      .map((m) => m.id)
    if (incomingIds.length === 0) return

    setSeenIncomingByPeer((prev) => {
      const merged = [...new Set([...(prev[selectedUser.id] || []), ...incomingIds])]
      const prevArr = prev[selectedUser.id] || []
      if (merged.length === prevArr.length && merged.every((id) => prevArr.includes(id))) return prev
      return { ...prev, [selectedUser.id]: merged }
    })
  }, [selectedUser?.id, currentUser?.id, allMessages])

  /** Message-backed notifications are read once that message id is marked seen (open thread). */
  useEffect(() => {
    const seenIds = new Set(Object.values(seenIncomingByPeer).flat())
    if (seenIds.size === 0) return
    setNotifications((prev) =>
      prev.map((n) => {
        if (!n.id.startsWith('msg-') || n.read) return n
        const mid = n.id.slice(4)
        return seenIds.has(mid) ? { ...n, read: true } : n
      })
    )
  }, [seenIncomingByPeer])

  useEffect(() => {
    if (!currentUser) return
    const prev = prevAllMessagesRef.current
    if (prev.length === 0) {
      prevAllMessagesRef.current = allMessages
      return
    }
    const prevIds = new Set(prev.map((m) => m.id))
    for (const m of allMessages) {
      if (prevIds.has(m.id)) continue
      if (m.recipient_id !== currentUser.id || m.sender_id === currentUser.id) continue
      if (selectedUser?.id === m.sender_id) continue
      const alreadySeen = seenIncomingByPeer[m.sender_id]?.includes(m.id)
      if (alreadySeen) continue
      const sender = users.find((u) => u.id === m.sender_id)
      const name = sender?.username || m.sender_username || 'Someone'
      const preview = stripModeTag(m.message)
      addNotification({
        id: `msg-${m.id}`,
        title: `New message from ${name}`,
        body: preview.length > 100 ? `${preview.slice(0, 100)}…` : preview,
      })
    }
    prevAllMessagesRef.current = allMessages
  }, [allMessages, currentUser, selectedUser?.id, users, addNotification, seenIncomingByPeer])

  useEffect(() => {
    const close = (e: MouseEvent) => {
      if (notifPanelRef.current && !notifPanelRef.current.contains(e.target as Node)) {
        setNotifOpen(false)
      }
    }
    document.addEventListener('click', close)
    return () => document.removeEventListener('click', close)
  }, [])

  const fetchUsers = async () => {
    try {
      const response = await fetch('/api/v1/users')
      if (response.ok) {
        const data = await response.json()
        setUsers(data)
      }
    } catch (error) {
      console.error('Failed to fetch users:', error)
    }
  }

  const handleSendMessage = async () => {
    if (!newMessage.trim() || !selectedUser || !currentUser) return

    setSending(true)
    const taggedMessage = `[${sendMode}]${newMessage}`

    try {
      const response = await fetch('/api/v1/messages', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          Authorization: `Bearer ${localStorage.getItem('token')}`,
        },
        body: JSON.stringify({
          sender_email: currentUser.email,
          recipient_email: selectedUser.email,
          message: taggedMessage,
          time_lock: null,
        }),
      })

      const data = await response.json()

      if (response.ok) {
        setNewMessage('')
        fetchInbox()
        addNotification({
          id: `sent-${Date.now()}`,
          title: 'Message sent',
          body: `Delivered to ${selectedUser.username}`,
          read: true,
        })
      } else {
        console.error(data.error?.message || 'Failed to send message')
        addNotification({
          id: `err-${Date.now()}`,
          title: 'Send failed',
          body: data.error?.message || 'Could not send message',
        })
      }
    } catch (e) {
      console.error('Network error. Check backend connection.', e)
      addNotification({
        id: `err-${Date.now()}`,
        title: 'Network error',
        body: 'Check that the backend is running.',
      })
    } finally {
      setSending(false)
    }
  }

  const unreadCount = notifications.filter((n) => !n.read).length

  const markAllNotificationsRead = () => {
    setNotifications((prev) => prev.map((n) => ({ ...n, read: true })))
  }

  const clearNotifications = () => setNotifications([])

  const conversationPartners = useMemo(
    () => users.filter((u) => u.id !== currentUser?.id),
    [users, currentUser?.id]
  )

  const filteredPartners = conversationPartners.filter((u) => {
    const q = userSearch.trim().toLowerCase()
    if (!q) return true
    return (
      u.username.toLowerCase().includes(q) ||
      u.email.toLowerCase().includes(q)
    )
  })

  const unreadForPeer = (peerId: string) => {
    if (!currentUser) return 0
    const seen = new Set(seenIncomingByPeer[peerId] || [])
    return allMessages.filter(
      (m) =>
        m.sender_id === peerId &&
        m.recipient_id === currentUser.id &&
        !seen.has(m.id)
    ).length
  }

  const othersCount = conversationPartners.length

  return (
    <div className="min-h-screen flex flex-col bg-canvas text-gray-900">
      <BrandNav variant="app" userName={currentUser?.username} />

      {/* Page header: welcome + notifications */}
      <header className="bg-white border-b border-black/[0.06] shadow-sm">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 py-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
          <div>
            <h1 className="text-xl sm:text-2xl font-bold text-gray-900 tracking-tight">
              Messages
            </h1>
            <p className="text-sm text-gray-600 mt-0.5">
              {currentUser ? (
                <>
                  Welcome back, <span className="font-semibold text-gray-800">{currentUser.username}</span>
                  <span className="text-gray-400 mx-1.5">·</span>
                  <span className="inline-flex items-center gap-1 text-emerald-700">
                    <span className="h-1.5 w-1.5 rounded-full bg-emerald-500 animate-pulse" aria-hidden />
                    Session active
                  </span>
                </>
              ) : (
                'Loading…'
              )}
            </p>
          </div>

          <div className="relative flex items-center gap-2" ref={notifPanelRef}>
            <button
              type="button"
              onClick={(e) => {
                e.stopPropagation()
                setNotifOpen((o) => !o)
              }}
              className="relative inline-flex items-center justify-center h-11 w-11 rounded-xl border border-gray-200 bg-gray-50 hover:bg-gray-100 transition shadow-sm"
              aria-expanded={notifOpen}
              aria-label="Notifications"
            >
              <Bell className="h-5 w-5 text-black" strokeWidth={2} />
              {unreadCount > 0 && (
                <span className="absolute -top-1 -right-1 min-w-[1.25rem] h-5 px-1 flex items-center justify-center rounded-full bg-brand text-white text-[10px] font-bold">
                  {unreadCount > 9 ? '9+' : unreadCount}
                </span>
              )}
            </button>

            {notifOpen && (
              <div
                className="absolute right-0 top-full mt-2 w-[min(100vw-2rem,22rem)] max-h-[70vh] overflow-hidden rounded-2xl border border-gray-200 bg-white shadow-xl z-50"
                role="dialog"
                aria-label="Notifications"
              >
                <div className="flex items-center justify-between px-4 py-3 border-b border-gray-100 bg-gray-50/80">
                  <span className="text-sm font-bold text-gray-900">Notifications</span>
                  <div className="flex gap-2">
                    <button
                      type="button"
                      onClick={markAllNotificationsRead}
                      className="text-xs font-semibold text-brand hover:underline"
                    >
                      Mark read
                    </button>
                    <button
                      type="button"
                      onClick={clearNotifications}
                      className="text-xs font-semibold text-gray-500 hover:text-gray-800"
                    >
                      Clear
                    </button>
                  </div>
                </div>
                <ul className="max-h-80 overflow-y-auto divide-y divide-gray-100">
                  {notifications.length === 0 ? (
                    <li className="px-4 py-8 text-center text-sm text-gray-500">No notifications yet</li>
                  ) : (
                    notifications.map((n) => (
                      <li
                        key={n.id}
                        className={`px-4 py-3 text-left ${n.read ? 'bg-white' : 'bg-brand/[0.04]'}`}
                      >
                        <p className="text-xs font-bold text-gray-900">{n.title}</p>
                        <p className="text-xs text-gray-600 mt-1 leading-snug">{n.body}</p>
                        <p className="text-[10px] text-gray-400 mt-1.5">
                          {new Date(n.createdAt).toLocaleTimeString([], {
                            hour: '2-digit',
                            minute: '2-digit',
                          })}
                        </p>
                      </li>
                    ))
                  )}
                </ul>
              </div>
            )}
          </div>
        </div>
      </header>

      <div className="flex-1 max-w-7xl mx-auto w-full px-4 sm:px-6 py-6 min-h-0">
        <div className="grid grid-cols-1 lg:grid-cols-12 gap-5 h-[calc(100vh-5.5rem-8.5rem)] min-h-[380px]">
          {/* Sidebar */}
          <aside className="lg:col-span-4 xl:col-span-3 flex flex-col min-h-0 bg-white rounded-2xl shadow-md border border-black/[0.06] overflow-hidden">
            <div className="p-4 border-b border-gray-100 bg-gradient-to-br from-gray-50 to-white">
              <div className="flex items-center gap-2 text-gray-900 mb-3">
                <div className="rounded-lg bg-brand/10 p-2">
                  <Users className="h-5 w-5 text-black" strokeWidth={2} />
                </div>
                <div>
                  <h2 className="font-bold text-gray-900 leading-tight">Conversations</h2>
                  <p className="text-xs text-gray-500">{othersCount} contact{othersCount !== 1 ? 's' : ''} available</p>
                </div>
              </div>
              <div className="relative">
                <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-gray-400" strokeWidth={2} />
                <input
                  type="search"
                  value={userSearch}
                  onChange={(e) => setUserSearch(e.target.value)}
                  placeholder="Search people…"
                  className="w-full pl-10 pr-3 py-2.5 rounded-xl border border-gray-200 bg-white text-sm text-gray-900 placeholder:text-gray-400 focus:ring-2 focus:ring-brand/30 focus:border-brand outline-none"
                />
              </div>
            </div>
            <div className="flex-1 overflow-y-auto p-2 space-y-1">
              {filteredPartners.map((user) => {
                const isActive = selectedUser?.id === user.id
                const initial = (user.username || '?').charAt(0).toUpperCase()
                const unread = unreadForPeer(user.id)
                return (
                  <button
                    key={user.id}
                    type="button"
                    onClick={() => setSelectedUser(user)}
                    className={`w-full flex items-center gap-3 p-3 rounded-xl text-left transition border ${
                      isActive
                        ? 'bg-brand/10 border-brand shadow-sm'
                        : 'border-transparent hover:bg-gray-50 hover:border-gray-100'
                    }`}
                  >
                    <div
                      className={`h-11 w-11 rounded-full flex items-center justify-center text-sm font-bold shrink-0 ${
                        isActive ? 'bg-brand text-white' : 'bg-gray-200 text-gray-700'
                      }`}
                    >
                      {initial}
                    </div>
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center justify-between gap-2">
                        <span className="font-semibold text-gray-900 truncate">{user.username}</span>
                        {unread > 0 && (
                          <span
                            className="min-w-[1.25rem] h-6 px-1.5 flex items-center justify-center rounded-full bg-brand text-white text-[11px] font-bold shrink-0 tabular-nums"
                            aria-label={`${unread} unread`}
                          >
                            {unread > 99 ? '99+' : unread}
                          </span>
                        )}
                      </div>
                      <p className="text-xs text-gray-500 truncate">{user.email}</p>
                    </div>
                  </button>
                )
              })}
              {filteredPartners.length === 0 && (
                <p className="text-sm text-gray-500 text-center py-8 px-2">No users match your search</p>
              )}
            </div>
          </aside>

          {/* Main chat */}
          <section className="lg:col-span-8 xl:col-span-9 flex flex-col min-h-0 bg-white rounded-2xl shadow-md border border-black/[0.06] overflow-hidden">
            {selectedUser ? (
              <>
                <div className="px-5 py-4 border-b border-gray-100 flex items-center gap-4 bg-gradient-to-r from-white to-gray-50/80 shrink-0">
                  <div className="h-12 w-12 rounded-full bg-brand text-white flex items-center justify-center text-lg font-bold shrink-0">
                    {selectedUser.username.charAt(0).toUpperCase()}
                  </div>
                  <div className="min-w-0 flex-1">
                    <h2 className="font-bold text-lg text-gray-900 truncate">{selectedUser.username}</h2>
                    <p className="text-sm text-gray-500 truncate">{selectedUser.email}</p>
                  </div>
                  <div className="hidden sm:flex items-center gap-2 shrink-0">
                    <span className="inline-flex items-center gap-1.5 text-xs font-semibold text-emerald-800 bg-emerald-50 border border-emerald-200 px-3 py-1.5 rounded-full">
                      <Shield className="h-3.5 w-3.5 text-black" strokeWidth={2} />
                      End-to-end ready
                    </span>
                  </div>
                </div>

                <div className="flex-1 min-h-0 overflow-y-auto p-4 sm:p-5 space-y-3 bg-[#f4f3f0]">
                  {threadMessages.length === 0 ? (
                    <div className="h-full flex flex-col items-center justify-center text-center px-6 py-12">
                      <div className="rounded-2xl bg-white p-6 shadow-sm border border-gray-100 max-w-sm">
                        <Sparkles className="h-10 w-10 text-black/80 mx-auto mb-3" strokeWidth={1.5} />
                        <p className="font-semibold text-gray-900">Start the conversation</p>
                        <p className="text-sm text-gray-600 mt-2 leading-relaxed">
                          Send a message below. Outgoing traffic can be labeled classical or post-quantum for this demo.
                        </p>
                      </div>
                    </div>
                  ) : (
                    threadMessages.map((msg) => {
                      const isSender = msg.sender_id === currentUser?.id
                      const raw = msg.message
                      const displayMode = modeFromMessage(raw)
                      const text = stripModeTag(raw)
                      const timeStr = msg.created_at
                        ? new Date(msg.created_at).toLocaleTimeString([], {
                            hour: '2-digit',
                            minute: '2-digit',
                          })
                        : ''

                      return (
                        <div
                          key={msg.id}
                          className={`flex ${isSender ? 'justify-end' : 'justify-start'}`}
                        >
                          <div className={`max-w-[85%] sm:max-w-md lg:max-w-lg ${isSender ? 'items-end' : 'items-start'} flex flex-col gap-1`}>
                            {!isSender && (
                              <span className="text-[11px] font-semibold text-gray-500 ml-1">
                                {msg.sender_username}
                              </span>
                            )}
                            <div
                              className={`relative px-4 py-3 rounded-2xl shadow-sm border ${
                                isSender
                                  ? 'bg-brand text-white border-brand/20 rounded-br-md'
                                  : 'bg-white border-gray-200 text-gray-900 rounded-bl-md'
                              }`}
                            >
                              <div className="flex items-center justify-between gap-3 mb-1.5">
                                <span
                                  className={`text-[10px] font-bold uppercase tracking-wide px-2 py-0.5 rounded-md ${
                                    displayMode === 'Classical'
                                      ? isSender
                                        ? 'bg-white/20 text-white'
                                        : 'bg-amber-100 text-amber-900'
                                      : isSender
                                        ? 'bg-white/20 text-white'
                                        : 'bg-emerald-100 text-emerald-900'
                                  }`}
                                >
                                  {displayMode === 'Classical' ? 'Classical' : 'ML-KEM'}
                                </span>
                                {timeStr && (
                                  <span
                                    className={`text-[10px] tabular-nums shrink-0 ${
                                      isSender ? 'text-white/70' : 'text-gray-400'
                                    }`}
                                  >
                                    {timeStr}
                                  </span>
                                )}
                              </div>
                              <p className={`text-sm leading-relaxed whitespace-pre-wrap break-words ${isSender ? 'text-white' : 'text-gray-900'}`}>
                                {text}
                              </p>
                            </div>
                            <button
                              type="button"
                              onClick={() => setInspectingId(msg.id)}
                              className="inline-flex items-center gap-1 px-1 text-[11px] font-medium text-gray-500 hover:text-gray-900"
                            >
                              <Microscope className="h-3.5 w-3.5" aria-hidden />
                              Inspect
                            </button>
                          </div>
                        </div>
                      )
                    })
                  )}
                </div>

                <div className="p-4 sm:p-5 border-t border-gray-100 bg-white shrink-0 space-y-3">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="text-xs font-semibold text-gray-500 uppercase tracking-wide">Send as</span>
                    <button
                      type="button"
                      onClick={() => setSendMode('Classical')}
                      className={`text-xs px-3 py-1.5 rounded-full border font-semibold transition ${
                        sendMode === 'Classical'
                          ? 'border-amber-500 bg-amber-50 text-amber-900'
                          : 'border-gray-200 text-gray-600 hover:border-gray-300'
                      }`}
                    >
                      Classical
                    </button>
                    <button
                      type="button"
                      onClick={() => setSendMode('PQC')}
                      className={`text-xs px-3 py-1.5 rounded-full border font-semibold transition ${
                        sendMode === 'PQC'
                          ? 'border-brand bg-brand/10 text-gray-900'
                          : 'border-gray-200 text-gray-600 hover:border-gray-300'
                      }`}
                    >
                      Post-quantum (ML-KEM)
                    </button>
                  </div>
                  <div className="flex gap-2 items-end">
                    <div className="flex-1 rounded-2xl border border-gray-200 bg-gray-50 focus-within:ring-2 focus-within:ring-brand/30 focus-within:border-brand transition-shadow">
                      <input
                        type="text"
                        value={newMessage}
                        onChange={(e) => setNewMessage(e.target.value)}
                        onKeyDown={(e) => e.key === 'Enter' && !e.shiftKey && handleSendMessage()}
                        placeholder="Write a message…"
                        className="w-full px-4 py-3.5 rounded-2xl bg-transparent text-gray-900 placeholder:text-gray-400 outline-none text-sm"
                        disabled={sending}
                      />
                    </div>
                    <button
                      type="button"
                      onClick={handleSendMessage}
                      disabled={!newMessage.trim() || sending}
                      className="h-[3.25rem] w-[3.25rem] sm:w-auto sm:px-6 rounded-2xl bg-brand hover:opacity-95 disabled:opacity-40 disabled:cursor-not-allowed text-white flex items-center justify-center gap-2 font-semibold shadow-md shadow-brand/20 shrink-0"
                      aria-label="Send message"
                    >
                      <Send className="h-5 w-5 sm:h-4 sm:w-4" strokeWidth={2} />
                      <span className="hidden sm:inline text-sm">Send</span>
                    </button>
                  </div>
                </div>
              </>
            ) : (
              <div className="flex-1 flex flex-col items-center justify-center p-8 text-center bg-gradient-to-b from-gray-50/50 to-white">
                <div className="rounded-3xl bg-white border border-gray-100 shadow-lg p-10 max-w-md">
                  <div className="mx-auto w-16 h-16 rounded-2xl bg-brand/10 flex items-center justify-center mb-4">
                    <Users className="h-8 w-8 text-black" strokeWidth={1.75} />
                  </div>
                  <h2 className="text-lg font-bold text-gray-900">Choose someone to chat with</h2>
                  <p className="text-sm text-gray-600 mt-2 leading-relaxed">
                    Pick a contact from the list on the left. You will only see threads with that person here.
                  </p>
                </div>
              </div>
            )}
          </section>
        </div>
      </div>
      {inspectingId && <MessageInspector messageId={inspectingId} onClose={() => setInspectingId(null)} />}
    </div>
  )
}

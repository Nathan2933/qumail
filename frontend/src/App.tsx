import { BrowserRouter as Router, Routes, Route } from 'react-router-dom'
import Dashboard from './pages/Dashboard'
import Login from './pages/Login'
import Register from './pages/Register'
import Messages from './pages/Messages'
import Security from './pages/Security'
import Chat from './pages/Chat'
import AdminLogin from './pages/AdminLogin'
import AdminDashboard from './pages/AdminDashboard'
import Simulator from './pages/Simulator'
import About from './pages/About'
import Contact from './pages/Contact'
import Benchmarks from './pages/Benchmarks'

function App() {
  return (
    <Router>
      <div className="min-h-screen bg-canvas">
        <Routes>
          {/* User Routes */}
          <Route path="/login" element={<Login />} />
          <Route path="/register" element={<Register />} />
          <Route path="/about" element={<About />} />
          <Route path="/contact" element={<Contact />} />
          <Route path="/" element={<Chat />} />
          <Route path="/dashboard" element={<Dashboard />} />
          <Route path="/messages" element={<Messages />} />
          <Route path="/security" element={<Security />} />
          <Route path="/simulator" element={<Simulator />} />
          <Route path="/benchmarks" element={<Benchmarks />} />
          
          {/* Admin Routes */}
          <Route path="/admin-login" element={<AdminLogin />} />
          <Route path="/admin-dashboard" element={<AdminDashboard />} />
        </Routes>
      </div>
    </Router>
  )
}

export default App


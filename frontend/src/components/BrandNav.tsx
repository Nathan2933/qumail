import { Link, NavLink, useNavigate } from 'react-router-dom'
import {
  LogOut,
  MessageCircle,
  LayoutDashboard,
  Inbox,
  Shield,
  Cpu,
  BarChart2,
} from 'lucide-react'

const shell = 'sticky top-0 z-50 bg-brand border-b border-black/10 shadow-sm'

function LogoMark() {
  return (
    <div className="grid grid-cols-2 gap-0.5 w-8 h-8 shrink-0" aria-hidden>
      {[0, 1, 2, 3].map((i) => (
        <div key={i} className="rounded-sm bg-white" />
      ))}
    </div>
  )
}

const linkBase = 'text-sm font-medium text-white/90 hover:text-white transition-colors'
const navLinkClass = ({ isActive }: { isActive: boolean }) =>
  `inline-flex items-center gap-1.5 ${linkBase} ${isActive ? 'text-white border-b-2 border-white pb-0.5' : ''}`

const outlineBtn =
  'inline-flex items-center justify-center px-4 py-2 rounded-lg border border-white text-white text-sm font-medium hover:bg-white/10 transition-colors'

type Props = {
  variant: 'marketing' | 'app' | 'admin' | 'adminLogin'
  userName?: string
}

export default function BrandNav({ variant, userName }: Props) {
  const navigate = useNavigate()

  const logoutUser = () => {
    localStorage.removeItem('token')
    localStorage.removeItem('user')
    navigate('/login')
  }

  const logoutAdmin = () => {
    localStorage.removeItem('admin_token')
    navigate('/admin-login')
  }

  return (
    <nav className={shell}>
      <div className="max-w-7xl mx-auto px-4 sm:px-6 h-[4.25rem] flex items-center justify-between gap-4">
        <Link
          to={variant === 'admin' ? '/admin-dashboard' : variant === 'app' ? '/' : '/login'}
          className="flex items-center gap-3 text-white min-w-0"
        >
          <LogoMark />
          <div className="leading-tight min-w-0">
            <div className="font-bold text-lg tracking-tight truncate">QuMail</div>
            <div className="text-[11px] text-white/80 font-normal truncate">
              {variant === 'admin' ? 'System administration' : 'Your trusted messaging layer'}
            </div>
          </div>
        </Link>

        {variant === 'marketing' && (
          <div className="hidden sm:flex items-center gap-5">
            <NavLink to="/login" className={navLinkClass} end>
              Home
            </NavLink>
            <NavLink to="/about" className={navLinkClass}>
              About
            </NavLink>
            <NavLink to="/contact" className={navLinkClass}>
              Contact
            </NavLink>
          </div>
        )}

        {variant === 'app' && (
          <div className="flex items-center gap-3 sm:gap-5 flex-wrap justify-end text-xs sm:text-sm max-w-[58%] sm:max-w-none">
            <NavLink to="/" className={navLinkClass} end>
              <MessageCircle className="h-4 w-4 text-white shrink-0 opacity-90" strokeWidth={2} aria-hidden />
              Chat
            </NavLink>
            <NavLink to="/dashboard" className={navLinkClass}>
              <LayoutDashboard className="h-4 w-4 text-white shrink-0 opacity-90" strokeWidth={2} aria-hidden />
              Dashboard
            </NavLink>
            <NavLink to="/messages" className={navLinkClass}>
              <Inbox className="h-4 w-4 text-white shrink-0 opacity-90" strokeWidth={2} aria-hidden />
              Messages
            </NavLink>
            <NavLink to="/security" className={navLinkClass}>
              <Shield className="h-4 w-4 text-white shrink-0 opacity-90" strokeWidth={2} aria-hidden />
              Security
            </NavLink>
            <NavLink to="/simulator" className={navLinkClass}>
              <Cpu className="h-4 w-4 text-white shrink-0 opacity-90" strokeWidth={2} aria-hidden />
              Simulator
            </NavLink>
            <NavLink to="/benchmarks" className={navLinkClass}>
              <BarChart2 className="h-4 w-4 text-white shrink-0 opacity-90" strokeWidth={2} aria-hidden />
              Benchmarks
            </NavLink>
          </div>
        )}

        {variant === 'admin' && (
          <div className="hidden sm:flex items-center gap-5">
            <Link to="/login" className={linkBase}>
              User login
            </Link>
          </div>
        )}

        <div className="flex items-center gap-2 sm:gap-3 shrink-0">
          {variant === 'marketing' && (
            <>
              <Link to="/login" className={outlineBtn}>
                Login
              </Link>
              <Link
                to="/register"
                className="inline-flex items-center justify-center px-4 py-2 rounded-lg bg-white text-brand font-semibold text-sm hover:bg-white/95 transition-colors"
              >
                Register
              </Link>
            </>
          )}

          {variant === 'app' && (
            <>
              {userName && (
                <span className="text-xs text-white/80 max-w-[120px] truncate hidden sm:inline">{userName}</span>
              )}
              <button
                type="button"
                onClick={logoutUser}
                className={`${outlineBtn} gap-1.5`}
                aria-label="Log out"
              >
                <LogOut className="h-4 w-4 text-white" />
                <span className="hidden sm:inline">Logout</span>
              </button>
            </>
          )}

          {variant === 'admin' && (
            <button
              type="button"
              onClick={logoutAdmin}
              className={`${outlineBtn} gap-1.5`}
              aria-label="Admin log out"
            >
              <LogOut className="h-4 w-4 text-white" />
              <span className="hidden sm:inline">Logout</span>
            </button>
          )}
        </div>
      </div>
    </nav>
  )
}

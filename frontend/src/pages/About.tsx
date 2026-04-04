import BrandNav from '../components/BrandNav'
import { Shield, Lock, MessageSquare } from 'lucide-react'

/** Public marketing copy only — no live stats or admin data. */
export default function About() {
  return (
    <div className="min-h-screen flex flex-col">
      <BrandNav variant="marketing" />
      <main className="flex-1 bg-canvas px-4 py-10 sm:py-14">
        <div className="max-w-2xl mx-auto">
          <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-8 sm:p-10">
            <h1 className="text-3xl font-bold text-gray-900">About QuMail</h1>
            <p className="text-gray-600 mt-3 leading-relaxed">
              QuMail is a messaging experience built around <strong className="text-gray-800">hybrid cryptography</strong>
              : modern post-quantum algorithms together with well-established classical schemes, so you are not tied to a
              single mathematical assumption.
            </p>

            <ul className="mt-8 space-y-4">
              <li className="flex gap-3">
                <Shield className="h-6 w-6 text-black shrink-0 mt-0.5" strokeWidth={2} />
                <div>
                  <p className="font-semibold text-gray-900">Defense in depth</p>
                  <p className="text-sm text-gray-600 mt-1">
                    Designed so that compromising one layer does not automatically expose your conversations.
                  </p>
                </div>
              </li>
              <li className="flex gap-3">
                <Lock className="h-6 w-6 text-black shrink-0 mt-0.5" strokeWidth={2} />
                <div>
                  <p className="font-semibold text-gray-900">Standards-aligned</p>
                  <p className="text-sm text-gray-600 mt-1">
                    Uses NIST-oriented PQC building blocks (e.g. ML-KEM / ML-DSA family algorithms) in combination with
                    classical key exchange and signatures where configured.
                  </p>
                </div>
              </li>
              <li className="flex gap-3">
                <MessageSquare className="h-6 w-6 text-black shrink-0 mt-0.5" strokeWidth={2} />
                <div>
                  <p className="font-semibold text-gray-900">Self-hosted friendly</p>
                  <p className="text-sm text-gray-600 mt-1">
                    Run the stack on your own infrastructure if you want full control over data and policy.
                  </p>
                </div>
              </li>
            </ul>

            <p className="mt-8 text-sm text-gray-500">
              Operational dashboards, live security telemetry, and system reports are available only after you sign in
              (and admin tools only to administrators). This page stays a simple product overview for everyone.
            </p>
          </div>
        </div>
      </main>
    </div>
  )
}

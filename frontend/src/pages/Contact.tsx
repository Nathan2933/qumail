import BrandNav from '../components/BrandNav'
import { Mail } from 'lucide-react'

/** Public contact placeholder — no internal or admin-only data. */
export default function Contact() {
  return (
    <div className="min-h-screen flex flex-col">
      <BrandNav variant="marketing" />
      <main className="flex-1 bg-canvas px-4 py-10 sm:py-14">
        <div className="max-w-lg mx-auto">
          <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-8 sm:p-10">
            <h1 className="text-3xl font-bold text-gray-900">Contact</h1>
            <p className="text-gray-600 mt-3 leading-relaxed">
              For questions about QuMail, deployments, or security practices, reach out through your organization&apos;s
              support channel or the maintainer of this instance.
            </p>
            <div className="mt-8 flex items-start gap-3 p-4 rounded-xl bg-gray-50 border border-gray-100">
              <Mail className="h-6 w-6 text-black shrink-0 mt-0.5" strokeWidth={2} />
              <div>
                <p className="font-semibold text-gray-900 text-sm">Email (example)</p>
                <p className="text-sm text-gray-600 mt-1">Replace with your real support address in production.</p>
              </div>
            </div>
          </div>
        </div>
      </main>
    </div>
  )
}

import { useEffect, useState } from 'react'
import {
  BarChart,
  Bar,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  Legend,
  ResponsiveContainer,
  LineChart,
  Line,
} from 'recharts'
import BrandNav from '../components/BrandNav'
import axios from 'axios'

interface BenchmarkRow {
  algorithm: string
  operation: string
  message_size_bytes: string
  iterations: string
  avg_us: string
  median_us: string
  min_us: string
  max_us: string
  stddev_us: string
  throughput_mb_s: string
}

export default function Benchmarks() {
  const [data, setData] = useState<BenchmarkRow[]>([])
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    const fetchBenchmarks = async () => {
      try {
        const response = await axios.get('http://localhost:8081/api/benchmarks')
        const csv = response.data
        const lines = csv.split('\n').filter((l: string) => l.trim().length > 0)
        if (lines.length > 1) {
          const headers = lines[0].split(',')
          const parsed = lines.slice(1).map((line: string) => {
            const values = line.split(',')
            const obj: any = {}
            headers.forEach((h: string, i: number) => {
              obj[h.trim()] = values[i]?.trim()
            })
            return obj as BenchmarkRow
          })
          setData(parsed)
        }
      } catch (err) {
        console.error('Failed to fetch benchmarks', err)
      } finally {
        setLoading(false)
      }
    }
    fetchBenchmarks()
  }, [])

  if (loading) {
    return (
      <div className="min-h-screen flex flex-col bg-canvas">
        <BrandNav variant="app" />
        <div className="flex-1 flex items-center justify-center">Loading benchmarks...</div>
      </div>
    )
  }

  if (data.length === 0) {
    return (
      <div className="min-h-screen flex flex-col bg-canvas">
        <BrandNav variant="app" />
        <div className="flex-1 flex items-center justify-center text-gray-500">No benchmark data found.</div>
      </div>
    )
  }

  // Group data
  const keyExchange = data.filter(d => 
    (d.algorithm === 'Kyber768' || d.algorithm === 'ECDH-P384') &&
    (d.operation === 'keygen' || d.operation === 'encapsulation' || d.operation === 'decapsulation' || d.operation === 'key_agreement')
  )

  const signatures = data.filter(d => 
    (d.algorithm === 'Dilithium3' || d.algorithm === 'ECDSA-P384') &&
    (d.operation === 'keygen' || d.operation === 'sign' || d.operation === 'verify')
  )

  const aesData = data.filter(d => d.algorithm === 'AES-256-GCM').map(d => ({
    ...d,
    sizeKB: parseInt(d.message_size_bytes) / 1024,
    median_us: parseFloat(d.median_us)
  }))

  const hybridData = data.filter(d => d.algorithm === 'Hybrid')

  // Prepare Key Exchange Chart Data
  const kxChartData = [
    {
      name: 'KeyGen',
      'Kyber768 (PQC)': parseFloat(keyExchange.find(d => d.algorithm === 'Kyber768' && d.operation === 'keygen')?.median_us || '0'),
      'ECDH-P384 (Classical)': parseFloat(keyExchange.find(d => d.algorithm === 'ECDH-P384' && d.operation === 'keygen')?.median_us || '0')
    },
    {
      name: 'Encaps / KeyAgree',
      'Kyber768 (PQC)': parseFloat(keyExchange.find(d => d.algorithm === 'Kyber768' && d.operation === 'encapsulation')?.median_us || '0'),
      'ECDH-P384 (Classical)': parseFloat(keyExchange.find(d => d.algorithm === 'ECDH-P384' && d.operation === 'key_agreement')?.median_us || '0')
    },
    {
      name: 'Decaps',
      'Kyber768 (PQC)': parseFloat(keyExchange.find(d => d.algorithm === 'Kyber768' && d.operation === 'decapsulation')?.median_us || '0'),
      'ECDH-P384 (Classical)': 0 // Not applicable separately
    }
  ]

  // Prepare Signatures Chart Data
  const sigChartData = [
    {
      name: 'KeyGen',
      'Dilithium3 (PQC)': parseFloat(signatures.find(d => d.algorithm === 'Dilithium3' && d.operation === 'keygen')?.median_us || '0'),
      'ECDSA-P384 (Classical)': parseFloat(signatures.find(d => d.algorithm === 'ECDSA-P384' && d.operation === 'keygen')?.median_us || '0')
    },
    {
      name: 'Sign',
      'Dilithium3 (PQC)': parseFloat(signatures.find(d => d.algorithm === 'Dilithium3' && d.operation === 'sign')?.median_us || '0'),
      'ECDSA-P384 (Classical)': parseFloat(signatures.find(d => d.algorithm === 'ECDSA-P384' && d.operation === 'sign')?.median_us || '0')
    },
    {
      name: 'Verify',
      'Dilithium3 (PQC)': parseFloat(signatures.find(d => d.algorithm === 'Dilithium3' && d.operation === 'verify')?.median_us || '0'),
      'ECDSA-P384 (Classical)': parseFloat(signatures.find(d => d.algorithm === 'ECDSA-P384' && d.operation === 'verify')?.median_us || '0')
    }
  ]

  return (
    <div className="min-h-screen flex flex-col bg-canvas">
      <BrandNav variant="app" />
      <main className="flex-1 container mx-auto px-4 py-8 max-w-7xl w-full">
        <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6 sm:p-8 mb-8">
          <h2 className="text-3xl font-bold text-gray-900">Performance Benchmarks</h2>
          <p className="text-gray-600 mt-1">Comparing Quantum-Safe (PQC) vs Classical Algorithms (Lower is better, time in µs)</p>
          
          <div className="mt-6 p-6 bg-slate-50 rounded-xl border border-slate-100">
            <h3 className="text-lg font-semibold text-slate-800 mb-4">How Benchmarks are Executed</h3>
            <div className="flex flex-col md:flex-row items-center justify-between gap-4 text-sm">
              <div className="flex-1 bg-white p-4 rounded-lg shadow-sm border border-slate-200 text-center w-full">
                <div className="font-bold text-indigo-600 mb-1">1. Environment</div>
                <div className="text-slate-600">Rust release mode, dedicated thread</div>
              </div>
              <div className="hidden md:block text-slate-300">➔</div>
              <div className="flex-1 bg-white p-4 rounded-lg shadow-sm border border-slate-200 text-center w-full">
                <div className="font-bold text-indigo-600 mb-1">2. Warm-up</div>
                <div className="text-slate-600">Execute algorithm to prime CPU cache</div>
              </div>
              <div className="hidden md:block text-slate-300">➔</div>
              <div className="flex-1 bg-white p-4 rounded-lg shadow-sm border border-slate-200 text-center w-full">
                <div className="font-bold text-indigo-600 mb-1">3. Measurement</div>
                <div className="text-slate-600">N iterations using std::time::Instant</div>
              </div>
              <div className="hidden md:block text-slate-300">➔</div>
              <div className="flex-1 bg-white p-4 rounded-lg shadow-sm border border-slate-200 text-center w-full">
                <div className="font-bold text-indigo-600 mb-1">4. Aggregation</div>
                <div className="text-slate-600">Calculate Min, Max, Median, and StdDev</div>
              </div>
            </div>
          </div>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-8 mb-8">
          {/* Key Exchange Comparison */}
          <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6">
            <h3 className="font-semibold mb-4 text-gray-900">Key Exchange: Kyber768 vs ECDH-P384</h3>
            <div className="h-80">
              <ResponsiveContainer width="100%" height="100%">
                <BarChart data={kxChartData} margin={{ top: 20, right: 30, left: 20, bottom: 5 }}>
                  <CartesianGrid strokeDasharray="3 3" vertical={false} stroke="#E5E7EB" />
                  <XAxis dataKey="name" axisLine={false} tickLine={false} tick={{fill: '#6B7280'}} />
                  <YAxis axisLine={false} tickLine={false} tick={{fill: '#6B7280'}} />
                  <Tooltip cursor={{fill: '#F3F4F6'}} contentStyle={{borderRadius: '8px', border: 'none', boxShadow: '0 4px 6px -1px rgb(0 0 0 / 0.1)'}} />
                  <Legend iconType="circle" wrapperStyle={{paddingTop: '20px'}} />
                  <Bar dataKey="Kyber768 (PQC)" fill="#10B981" radius={[4, 4, 0, 0]} />
                  <Bar dataKey="ECDH-P384 (Classical)" fill="#6366F1" radius={[4, 4, 0, 0]} />
                </BarChart>
              </ResponsiveContainer>
            </div>
          </div>

          {/* Signatures Comparison */}
          <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6">
            <h3 className="font-semibold mb-4 text-gray-900">Signatures: Dilithium3 vs ECDSA-P384</h3>
            <div className="h-80">
              <ResponsiveContainer width="100%" height="100%">
                <BarChart data={sigChartData} margin={{ top: 20, right: 30, left: 20, bottom: 5 }}>
                  <CartesianGrid strokeDasharray="3 3" vertical={false} stroke="#E5E7EB" />
                  <XAxis dataKey="name" axisLine={false} tickLine={false} tick={{fill: '#6B7280'}} />
                  <YAxis axisLine={false} tickLine={false} tick={{fill: '#6B7280'}} />
                  <Tooltip cursor={{fill: '#F3F4F6'}} contentStyle={{borderRadius: '8px', border: 'none', boxShadow: '0 4px 6px -1px rgb(0 0 0 / 0.1)'}} />
                  <Legend iconType="circle" wrapperStyle={{paddingTop: '20px'}} />
                  <Bar dataKey="Dilithium3 (PQC)" fill="#10B981" radius={[4, 4, 0, 0]} />
                  <Bar dataKey="ECDSA-P384 (Classical)" fill="#F59E0B" radius={[4, 4, 0, 0]} />
                </BarChart>
              </ResponsiveContainer>
            </div>
          </div>

          {/* AES Performance */}
          <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6 lg:col-span-2">
            <h3 className="font-semibold mb-4 text-gray-900">AES-256-GCM Performance (Median µs) by Message Size</h3>
            <div className="h-80">
              <ResponsiveContainer width="100%" height="100%">
                <LineChart data={aesData.filter(d => d.operation === 'encrypt')} margin={{ top: 20, right: 30, left: 20, bottom: 5 }}>
                  <CartesianGrid strokeDasharray="3 3" vertical={false} stroke="#E5E7EB" />
                  <XAxis dataKey="sizeKB" name="Size (KB)" unit=" KB" axisLine={false} tickLine={false} tick={{fill: '#6B7280'}} />
                  <YAxis axisLine={false} tickLine={false} tick={{fill: '#6B7280'}} />
                  <Tooltip cursor={{fill: '#F3F4F6'}} contentStyle={{borderRadius: '8px', border: 'none', boxShadow: '0 4px 6px -1px rgb(0 0 0 / 0.1)'}} />
                  <Legend iconType="circle" wrapperStyle={{paddingTop: '20px'}} />
                  <Line type="monotone" dataKey="median_us" name="Encrypt (µs)" stroke="#3B82F6" strokeWidth={3} dot={{r: 6, fill: '#3B82F6', strokeWidth: 0}} activeDot={{r: 8}} />
                </LineChart>
              </ResponsiveContainer>
            </div>
          </div>
        </div>

        {/* Raw Data Table */}
        <div className="bg-white rounded-2xl shadow-lg border border-black/5 p-6 overflow-hidden">
          <h3 className="font-semibold mb-4 text-gray-900">Raw Benchmark Data</h3>
          <div className="overflow-x-auto">
            <table className="w-full text-sm text-left">
              <thead className="text-xs text-gray-700 uppercase bg-gray-50 border-b border-gray-200">
                <tr>
                  <th className="px-4 py-3">Algorithm</th>
                  <th className="px-4 py-3">Operation</th>
                  <th className="px-4 py-3">Msg Size</th>
                  <th className="px-4 py-3">Iters</th>
                  <th className="px-4 py-3">Avg (µs)</th>
                  <th className="px-4 py-3">Median (µs)</th>
                  <th className="px-4 py-3">Min (µs)</th>
                  <th className="px-4 py-3">Max (µs)</th>
                  <th className="px-4 py-3">StdDev (µs)</th>
                  <th className="px-4 py-3">Throughput (MB/s)</th>
                </tr>
              </thead>
              <tbody>
                {data.map((row, idx) => (
                  <tr key={idx} className="border-b border-gray-100 hover:bg-gray-50">
                    <td className="px-4 py-2 font-medium text-gray-900">{row.algorithm}</td>
                    <td className="px-4 py-2 text-gray-600">{row.operation}</td>
                    <td className="px-4 py-2 text-gray-600">{row.message_size_bytes}</td>
                    <td className="px-4 py-2 text-gray-600">{row.iterations}</td>
                    <td className="px-4 py-2 text-gray-600">{parseFloat(row.avg_us).toFixed(2)}</td>
                    <td className="px-4 py-2 text-gray-900 font-semibold">{parseFloat(row.median_us).toFixed(2)}</td>
                    <td className="px-4 py-2 text-gray-600">{parseFloat(row.min_us).toFixed(2)}</td>
                    <td className="px-4 py-2 text-gray-600">{parseFloat(row.max_us).toFixed(2)}</td>
                    <td className="px-4 py-2 text-gray-600">{parseFloat(row.stddev_us).toFixed(2)}</td>
                    <td className="px-4 py-2 text-gray-600">{row.throughput_mb_s ? parseFloat(row.throughput_mb_s).toFixed(2) : '-'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </main>
    </div>
  )
}

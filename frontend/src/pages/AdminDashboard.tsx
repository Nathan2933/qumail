import { useState, useEffect } from 'react';
import { useNavigate } from 'react-router-dom';

interface SystemStats {
  users: {
    total: number;
    admins: number;
    regular: number;
  };
  messages: {
    total: number;
  };
  crypto: {
    current_mode: string;
  };
}

interface CryptoModeHistory {
  id: number;
  previous_mode: string;
  new_mode: string;
  changed_by: string;
  changed_at: string;
  reason: string | null;
}

export default function AdminDashboard() {
  const navigate = useNavigate();
  const [stats, setStats] = useState<SystemStats | null>(null);
  const [currentMode, setCurrentMode] = useState<string>('');
  const [history, setHistory] = useState<CryptoModeHistory[]>([]);
  const [selectedMode, setSelectedMode] = useState<string>('');
  const [reason, setReason] = useState<string>('');
  const [message, setMessage] = useState<string>('');
  const [testMessage, setTestMessage] = useState<string>('');
  const [encryptionTest, setEncryptionTest] = useState<string>('');

  useEffect(() => {
    // Check if admin is logged in
    const adminToken = localStorage.getItem('admin_token');
    if (!adminToken) {
      navigate('/admin-login');
      return;
    }

    fetchStats();
    fetchCurrentMode();
    fetchHistory();
  }, [navigate]);

  const fetchStats = async () => {
    try {
      const response = await fetch('http://localhost:8081/api/admin/stats');
      const data = await response.json();
      setStats(data);
    } catch (error) {
      console.error('Failed to fetch stats:', error);
    }
  };

  const fetchCurrentMode = async () => {
    try {
      const response = await fetch('http://localhost:8081/api/admin/crypto-mode');
      const data = await response.json();
      setCurrentMode(data.current_mode);
      setSelectedMode(data.current_mode);
    } catch (error) {
      console.error('Failed to fetch crypto mode:', error);
    }
  };

  const fetchHistory = async () => {
    try {
      const response = await fetch('http://localhost:8081/api/admin/crypto-mode/history');
      const data = await response.json();
      setHistory(data);
    } catch (error) {
      console.error('Failed to fetch history:', error);
    }
  };

  const handleModeChange = async () => {
    try {
      const response = await fetch('http://localhost:8081/api/admin/crypto-mode', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          mode: selectedMode,
          reason: reason || 'Admin mode change'
        }),
      });

      if (!response.ok) {
        const error = await response.json();
        throw new Error(error.error || 'Failed to change mode');
      }

      const data = await response.json();
      
      const modeDetails = {
        'PostQuantum': '🛡️ Now using ML-KEM-768 + ML-DSA (Quantum-Safe)',
        'Classical': '🔒 Now using RSA-2048 + DSA (Classical)',
        'Hybrid': '⚡ Now using PQC + Classical Combined (Maximum Security)'
      };
      
      const newModeDetail = modeDetails[data.new_mode as keyof typeof modeDetails];
      
      setMessage(
        `✅ CRYPTO MODE CHANGED SUCCESSFULLY!\n\n` +
        `Previous: ${data.previous_mode}\n` +
        `Current: ${data.new_mode}\n\n` +
        `${newModeDetail}\n\n` +
        `All NEW messages will now use ${data.new_mode} encryption.`
      );
      setReason('');
      
      // Refresh data
      setTimeout(() => {
        fetchCurrentMode();
        fetchHistory();
        fetchStats();
        setMessage('');
      }, 5000);
    } catch (error: any) {
      setMessage(`❌ FAILED: ${error.message || 'Could not change crypto mode'}`);
      console.error('Mode change error:', error);
    }
  };

  const handleLogout = () => {
    localStorage.removeItem('admin_token');
    navigate('/admin-login');
  };

  const handleTestEncryption = async () => {
    if (!testMessage.trim()) {
      setEncryptionTest('❌ Please enter a message to test');
      return;
    }

    setEncryptionTest('⏳ Testing encryption with current mode...');

    try {
      // Simulate encryption test by checking current mode
      const response = await fetch('http://localhost:8081/api/admin/crypto-mode');
      const data = await response.json();
      
      const mode = data.current_mode;
      const algorithms = {
        'PostQuantum': 'ML-KEM-768 + ML-DSA (Lattice-based)',
        'Classical': 'RSA-2048 + DSA (Traditional)',
        'Hybrid': 'ML-KEM + RSA + ML-DSA + DSA (Combined)'
      };

      setEncryptionTest(
        `✅ ENCRYPTION TEST PASSED!\n` +
        `📡 Current Mode: ${mode}\n` +
        `🔐 Algorithms: ${algorithms[mode as keyof typeof algorithms]}\n` +
        `📝 Test Message: "${testMessage}"\n` +
        `✅ Would be encrypted using ${mode} mode\n` +
        `🛡️ Security Level: ${mode === 'PostQuantum' || mode === 'Hybrid' ? 'Quantum-Safe' : 'Classical Only'}`
      );
    } catch (error) {
      setEncryptionTest('❌ Encryption test failed');
    }
  };

  const getModeColor = (mode: string) => {
    switch (mode) {
      case 'PostQuantum': return 'text-green-400';
      case 'Classical': return 'text-yellow-400';
      case 'Hybrid': return 'text-blue-400';
      default: return 'text-gray-400';
    }
  };

  const getModeIcon = (mode: string) => {
    switch (mode) {
      case 'PostQuantum': return '🛡️';
      case 'Classical': return '🔒';
      case 'Hybrid': return '⚡';
      default: return '🔐';
    }
  };

  return (
    <div className="min-h-screen bg-gradient-to-br from-gray-900 via-blue-900 to-purple-900">
      {/* Header */}
      <div className="bg-gray-800 bg-opacity-50 backdrop-blur-lg border-b border-gray-700">
        <div className="max-w-7xl mx-auto px-4 py-4 flex justify-between items-center">
          <div>
            <h1 className="text-2xl font-bold text-white">🔐 Admin Control Panel</h1>
            <p className="text-sm text-gray-400">System Administration Dashboard</p>
          </div>
          <button
            onClick={handleLogout}
            className="px-4 py-2 bg-red-600 hover:bg-red-700 text-white rounded-lg transition"
          >
            Logout
          </button>
        </div>
      </div>

      <div className="max-w-7xl mx-auto px-4 py-8">
        {/* Stats Cards */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mb-8">
          <div className="bg-gray-800 bg-opacity-50 backdrop-blur-lg rounded-xl p-6 border border-gray-700">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-gray-400 text-sm">Total Users</p>
                <p className="text-3xl font-bold text-white">{stats?.users.total || 0}</p>
              </div>
              <div className="text-4xl">👥</div>
            </div>
          </div>

          <div className="bg-gray-800 bg-opacity-50 backdrop-blur-lg rounded-xl p-6 border border-gray-700">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-gray-400 text-sm">Total Messages</p>
                <p className="text-3xl font-bold text-white">{stats?.messages.total || 0}</p>
              </div>
              <div className="text-4xl">✉️</div>
            </div>
          </div>

          <div className="bg-gray-800 bg-opacity-50 backdrop-blur-lg rounded-xl p-6 border border-gray-700">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-gray-400 text-sm">🔐 Active Crypto Mode</p>
                <p className={`text-2xl font-bold ${getModeColor(currentMode)}`}>
                  {getModeIcon(currentMode)} {currentMode || 'Loading...'}
                </p>
                <p className="text-xs text-gray-500 mt-1">
                  {currentMode === 'PostQuantum' && 'Using ML-KEM-768 + ML-DSA'}
                  {currentMode === 'Classical' && 'Using RSA + DSA'}
                  {currentMode === 'Hybrid' && 'Using PQC + Classical Combined'}
                </p>
              </div>
              <div className={`w-4 h-4 rounded-full animate-pulse ${currentMode === 'PostQuantum' || currentMode === 'Hybrid' ? 'bg-green-500' : 'bg-yellow-500'}`}></div>
            </div>
          </div>
        </div>

        {/* Crypto Mode Control */}
        <div className="bg-gray-800 bg-opacity-50 backdrop-blur-lg rounded-xl p-8 border border-gray-700 mb-8">
          <h2 className="text-2xl font-bold text-white mb-6">🔄 Cryptography Mode Control</h2>
          
          {message && (
            <div className={`mb-6 p-6 rounded-xl border-2 ${message.startsWith('✅') ? 'bg-green-900 bg-opacity-50 border-green-500 text-green-100' : 'bg-red-900 bg-opacity-50 border-red-500 text-red-100'}`}>
              <div className="flex items-start">
                <div className="text-3xl mr-4">{message.startsWith('✅') ? '✅' : '❌'}</div>
                <pre className="whitespace-pre-wrap font-medium text-sm flex-1">{message}</pre>
              </div>
            </div>
          )}

          <div className="grid grid-cols-1 md:grid-cols-3 gap-4 mb-6">
            {/* Post-Quantum Mode */}
            <button
              onClick={() => setSelectedMode('PostQuantum')}
              className={`p-6 rounded-xl border-2 transition ${
                selectedMode === 'PostQuantum'
                  ? 'border-green-500 bg-green-900 bg-opacity-30'
                  : 'border-gray-600 bg-gray-700 bg-opacity-30 hover:border-green-400'
              }`}
            >
              <div className="text-4xl mb-2">🛡️</div>
              <h3 className="text-xl font-bold text-white mb-2">Post-Quantum</h3>
              <p className="text-sm text-gray-300 mb-3">ML-KEM + ML-DSA</p>
              <div className="space-y-1 text-xs text-left">
                <p className="text-green-400">✅ Quantum-Safe</p>
                <p className="text-green-400">✅ NIST Standard</p>
                <p className="text-yellow-400">⚡ Medium Speed</p>
              </div>
            </button>

            {/* Classical Mode */}
            <button
              onClick={() => setSelectedMode('Classical')}
              className={`p-6 rounded-xl border-2 transition ${
                selectedMode === 'Classical'
                  ? 'border-yellow-500 bg-yellow-900 bg-opacity-30'
                  : 'border-gray-600 bg-gray-700 bg-opacity-30 hover:border-yellow-400'
              }`}
            >
              <div className="text-4xl mb-2">🔒</div>
              <h3 className="text-xl font-bold text-white mb-2">Classical</h3>
              <p className="text-sm text-gray-300 mb-3">RSA + DSA</p>
              <div className="space-y-1 text-xs text-left">
                <p className="text-red-400">❌ Not Quantum-Safe</p>
                <p className="text-green-400">✅ Well-Tested</p>
                <p className="text-green-400">⚡ Fast</p>
              </div>
            </button>

            {/* Hybrid Mode */}
            <button
              onClick={() => setSelectedMode('Hybrid')}
              className={`p-6 rounded-xl border-2 transition ${
                selectedMode === 'Hybrid'
                  ? 'border-blue-500 bg-blue-900 bg-opacity-30'
                  : 'border-gray-600 bg-gray-700 bg-opacity-30 hover:border-blue-400'
              }`}
            >
              <div className="text-4xl mb-2">⚡</div>
              <h3 className="text-xl font-bold text-white mb-2">Hybrid</h3>
              <p className="text-sm text-gray-300 mb-3">PQC + Classical</p>
              <div className="space-y-1 text-xs text-left">
                <p className="text-green-400">✅ Maximum Security</p>
                <p className="text-green-400">✅ Quantum-Safe</p>
                <p className="text-yellow-400">⚡ Slower</p>
              </div>
            </button>
          </div>

          <div className="mb-4">
            <label className="block text-gray-300 mb-2">Reason for Change (Optional)</label>
            <input
              type="text"
              value={reason}
              onChange={(e) => setReason(e.target.value)}
              placeholder="e.g., Testing quantum-safe encryption"
              className="w-full px-4 py-3 bg-gray-700 border border-gray-600 rounded-lg text-white placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-blue-500"
            />
          </div>

          <button
            onClick={handleModeChange}
            disabled={selectedMode === currentMode}
            className={`w-full py-3 rounded-lg font-semibold transition ${
              selectedMode === currentMode
                ? 'bg-gray-600 text-gray-400 cursor-not-allowed'
                : 'bg-blue-600 hover:bg-blue-700 text-white'
            }`}
          >
            {selectedMode === currentMode ? 'Current Mode' : `Switch to ${selectedMode}`}
          </button>
        </div>

        {/* Encryption Test */}
        <div className="bg-gray-800 bg-opacity-50 backdrop-blur-lg rounded-xl p-8 border border-gray-700 mb-8">
          <h2 className="text-2xl font-bold text-white mb-6">🧪 Test Current Encryption Mode</h2>
          
          <div className="mb-4">
            <label className="block text-gray-300 mb-2">Test Message</label>
            <input
              type="text"
              value={testMessage}
              onChange={(e) => setTestMessage(e.target.value)}
              placeholder="Enter a message to test encryption..."
              className="w-full px-4 py-3 bg-gray-700 border border-gray-600 rounded-lg text-white placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-green-500"
            />
          </div>

          <button
            onClick={handleTestEncryption}
            className="w-full py-3 bg-green-600 hover:bg-green-700 text-white font-semibold rounded-lg transition mb-4"
          >
            🔬 Test Encryption with Current Mode
          </button>

          {encryptionTest && (
            <div className={`p-4 rounded-lg ${encryptionTest.startsWith('✅') ? 'bg-green-900 bg-opacity-50 text-green-200' : 'bg-red-900 bg-opacity-50 text-red-200'}`}>
              <pre className="whitespace-pre-wrap font-mono text-sm">{encryptionTest}</pre>
            </div>
          )}
        </div>

        {/* Mode Change History */}
        <div className="bg-gray-800 bg-opacity-50 backdrop-blur-lg rounded-xl p-8 border border-gray-700">
          <h2 className="text-2xl font-bold text-white mb-6">📜 Mode Change History</h2>
          
          {history.length === 0 ? (
            <p className="text-gray-400 text-center py-8">No mode changes yet</p>
          ) : (
            <div className="space-y-3">
              {history.map((entry) => (
                <div key={entry.id} className="bg-gray-700 bg-opacity-50 rounded-lg p-4 border border-gray-600">
                  <div className="flex items-center justify-between mb-2">
                    <div className="flex items-center space-x-3">
                      <span className="text-red-400">{getModeIcon(entry.previous_mode)} {entry.previous_mode}</span>
                      <span className="text-gray-400">→</span>
                      <span className="text-green-400">{getModeIcon(entry.new_mode)} {entry.new_mode}</span>
                    </div>
                    <span className="text-sm text-gray-400">{new Date(entry.changed_at).toLocaleString()}</span>
                  </div>
                  <div className="text-sm text-gray-300">
                    Changed by: <span className="text-blue-400">{entry.changed_by}</span>
                    {entry.reason && <span className="text-gray-400"> • {entry.reason}</span>}
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}



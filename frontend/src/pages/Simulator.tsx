import { useState, useEffect } from 'react';
import { useNavigate } from 'react-router-dom';
import { Shield, AlertTriangle, Cpu, FastForward, Lock, Unlock, ArrowLeft, Activity } from 'lucide-react';
import { Link } from 'react-router-dom';
import BrandNav from '../components/BrandNav';

export default function Simulator() {
  const navigate = useNavigate();
  useEffect(() => {
    if (!localStorage.getItem('token')) navigate('/login', { replace: true });
  }, [navigate]);

  const [isRunning, setIsRunning] = useState(false);
  const [qubits, setQubits] = useState(0);
  const [hasFinished, setHasFinished] = useState(false);

  // Classical State
  const [classicalProgress, setClassicalProgress] = useState(0);
  const [classicalStatus, setClassicalStatus] = useState('Standby');
  const [classicalKey, setClassicalKey] = useState('********************************');

  // PQC State
  const [pqcProgress, setPqcProgress] = useState(0);
  const [pqcStatus, setPqcStatus] = useState('Standby');
  const [pqcKey, setPqcKey] = useState('****************************************************************');
  const [pqcTime, setPqcTime] = useState(0);

  const formatNumber = (num: number) => {
    return new Intl.NumberFormat('en-US').format(Math.floor(num));
  };



  const startAttack = async () => {
    setIsRunning(true);
    setHasFinished(false);
    setQubits(0);
    
    setClassicalProgress(0);
    setClassicalStatus('Fetching Real Keys From API...');
    setClassicalKey('********************************');
    
    setPqcProgress(0);
    setPqcStatus('Fetching Real Keys From API...');
    setPqcTime(0);

    let fetchedClassical = '';
    let fetchedPqc = '';

    try {
      const response = await fetch('/api/v1/security/demo-keys');
      if (response.ok) {
        const data = await response.json();
        fetchedClassical = data.classical_key;
        fetchedPqc = data.pqc_key;
        // Display initial portions of the real keys
        // Display initial portions of the real keys
        setClassicalKey(fetchedClassical.substring(0, 32) + '...');
        setPqcKey(fetchedPqc.substring(0, 64) + '...');
      }
    } catch (e) {
      console.error('Failed to fetch real keys', e);
    }

    setClassicalStatus('Allocating Qubits...');
    setPqcStatus('Allocating Qubits...');

    // 1. Qubit Allocation Phase
    const qubitInterval = setInterval(() => {
      setQubits(prev => {
        if (prev >= 4096) {
          clearInterval(qubitInterval);
          startCrackingPhase(fetchedClassical, fetchedPqc);
          return 4096;
        }
        return prev + Math.floor(Math.random() * 150) + 50;
      });
    }, 100);
  };

  const startCrackingPhase = (cKey: string, pKey: string) => {
    // 2. Classical Cracking (Shor's Algorithm - Fast)
    setClassicalStatus("Running Shor's Algorithm...");
    let cProg = 0;
    const classicalInterval = setInterval(() => {
      cProg += 1.2;
      if (cProg >= 100) {
        clearInterval(classicalInterval);
        setClassicalProgress(100);
        setClassicalStatus('COMPROMISED IN 4 HOURS');
        setClassicalKey(cKey ? cKey.substring(0, 32) + ' [SECRET EXTRACTED!]' : 'SECRET EXTRACTED!');
        setHasFinished(true); // Since classical finishes first, we open the "reset" option
      } else {
        setClassicalProgress(cProg);
        // Scramble key effect highlighting the crack progress
        setClassicalKey(Math.random().toString(36).substring(2, 32).toUpperCase());
      }
    }, 50);

    // 3. PQC Cracking (Grover's/Lattice Reduction - Impossibly Slow)
    setPqcStatus('Attempting Lattice Reduction...');
    let pTime = 0;
    
    const pqcInterval = setInterval(() => {
      // Progress barely moves
      setPqcProgress(prev => Math.min(prev + 0.0005, 0.001));
      
      // Time increments wildly to simulate trillions of years passing
      pTime += 80000000000; // 80 billion years per tick
      if (pTime > 340000000000000) { // Max out around 340 trillion years
        clearInterval(pqcInterval);
        setPqcTime(340000000000000);
        setPqcStatus('SECURE: Outlived the Universe');
        // Show a huge chunk of the real ML-KEM key to show its mathematical complexity
        setPqcKey(pKey ? pKey.substring(0, 256) + '...' : 'SECURE LATTICE KEY');
      } else {
        setPqcTime(pTime);
        // Key remains scrambled and uncrackable
        setPqcKey(Math.random().toString(36).substring(2, 64).toUpperCase());
      }
    }, 50);
  };

  return (
    <div className="min-h-screen flex flex-col bg-canvas text-gray-900">
      <BrandNav variant="app" />
      <div className="flex-1 p-4 sm:p-6 relative overflow-hidden">
      <div className="absolute inset-0 opacity-[0.07] pointer-events-none" 
           style={{ backgroundImage: 'linear-gradient(rgba(255,255,255,0.15) 1px, transparent 1px), linear-gradient(90deg, rgba(255,255,255,0.15) 1px, transparent 1px)', backgroundSize: '40px 40px' }} />

      <div className="max-w-7xl mx-auto relative z-10">
        
        {/* Header */}
        <div className="flex justify-between items-center mb-8 bg-gray-900/60 p-4 rounded-2xl border border-gray-700 backdrop-blur-md shadow-2xl">
          <div className="flex items-center space-x-4">
            <Link to="/" className="p-2 bg-gray-800 hover:bg-gray-700 rounded-lg transition">
              <ArrowLeft className="h-5 w-5 text-gray-300" />
            </Link>
            <Shield className="h-10 w-10 text-quantum-400" />
            <div>
              <h1 className="text-3xl font-extrabold tracking-tight bg-gradient-to-r from-quantum-400 to-purple-400 bg-clip-text text-transparent">
                Quantum Attack Simulator
              </h1>
              <p className="text-sm text-gray-400 font-medium tracking-wide border-t border-gray-700/50 pt-1 mt-1">
                Visualizing Shor&apos;s Algorithm vs Lattice Cryptography
              </p>
            </div>
          </div>
          
          <div className="flex items-center space-x-6 bg-gray-800/80 px-6 py-3 rounded-xl border border-gray-700">
            <div className="flex flex-col items-center">
              <span className="text-xs text-gray-400 uppercase tracking-wider font-bold mb-1">Target</span>
              <span className="text-sm font-bold text-red-400 animate-pulse flex items-center"><Unlock className="w-3 h-3 mr-1"/> ECC-384</span>
            </div>
            <div className="h-8 w-px bg-gray-700"></div>
            <div className="flex flex-col items-center">
              <span className="text-xs text-gray-400 uppercase tracking-wider font-bold mb-1">Target</span>
              <span className="text-sm font-bold text-quantum-400 flex items-center"><Lock className="w-3 h-3 mr-1"/> ML-KEM-768</span>
            </div>
          </div>
        </div>

        {/* Global Control Panel */}
        <div className="flex justify-between items-center mb-10 bg-gray-800/40 p-6 rounded-2xl border border-gray-700 backdrop-blur-sm shadow-inner">
          <div className="flex items-center space-x-6">
            <div className="relative">
              <Cpu className={`h-12 w-12 ${isRunning ? 'text-blue-400 animate-bounce' : 'text-gray-500'}`} />
              {isRunning && <span className="absolute -top-1 -right-1 flex h-3 w-3">
                <span className="animate-ping absolute inline-flex h-full w-full rounded-full bg-blue-400 opacity-75"></span>
                <span className="relative inline-flex rounded-full h-3 w-3 bg-blue-500"></span>
              </span>}
            </div>
            <div>
              <p className="text-sm text-gray-400 uppercase tracking-wider font-bold">Logical Qubits Allocated</p>
              <p className="text-4xl font-mono font-bold text-white tracking-widest leading-none mt-1">
                {qubits.toString().padStart(4, '0')} <span className="text-lg text-gray-500">/ 4096</span>
              </p>
            </div>
          </div>
          <div>
            <button
              onClick={startAttack}
              disabled={isRunning && !hasFinished}
              className={`px-8 py-4 rounded-xl font-bold uppercase tracking-widest text-sm transition-all shadow-lg flex items-center space-x-3
                ${isRunning && !hasFinished 
                  ? 'bg-gray-700 text-gray-400 cursor-not-allowed border border-gray-600' 
                  : 'bg-gradient-to-r from-red-600 to-red-800 hover:from-red-500 hover:to-red-700 text-white shadow-red-500/30'}`}
            >
              {isRunning && !hasFinished ? (
                <><Activity className="h-5 w-5 animate-spin" /> <span>Simulation Running</span></>
              ) : (
                <><FastForward className="h-5 w-5" /> <span>{hasFinished ? 'Run Again' : 'Initiate Attack'}</span></>
              )}
            </button>
          </div>
        </div>

        {/* Attack Split Screen */}
        <div className="grid grid-cols-1 md:grid-cols-2 gap-8">
          
          {/* LEFT: Classical ECC */}
          <div className={`rounded-3xl p-8 border backdrop-blur-md shadow-2xl transition-all duration-500 transform
            ${classicalProgress === 100 ? 'bg-red-900/20 border-red-500/50 shadow-red-900/50 scale-[1.02]' : 'bg-gray-800/40 border-gray-700'}`}>
            <div className="flex justify-between items-start mb-6">
              <div>
                <h2 className="text-2xl font-bold mb-1 flex items-center">
                  Classical Server
                  {classicalProgress === 100 && <AlertTriangle className="h-5 w-5 ml-2 text-red-500 animate-ping" />}
                </h2>
                <p className="text-sm text-gray-400">Target: ECC-384 Key Exchange</p>
              </div>
              <span className={`px-4 py-1.5 rounded-full text-xs font-bold uppercase tracking-wider flex items-center
                ${classicalProgress === 100 ? 'bg-red-500/20 text-red-400' : 'bg-gray-700 text-gray-300'}`}>
                {classicalProgress === 100 ? <Unlock className="w-3 h-3 mr-1"/> : <Lock className="w-3 h-3 mr-1"/>}
                {classicalStatus}
              </span>
            </div>

            <div className="bg-black/50 rounded-xl p-6 font-mono text-sm border border-gray-700 mb-8 shadow-inner overflow-hidden relative">
              <div className="absolute top-0 left-0 w-full h-1 bg-gradient-to-r from-transparent via-red-500 to-transparent opacity-50"></div>
              <p className="text-gray-500 mb-2">Algorithm: Shor&apos;s Factoring</p>
              <p className={`text-lg font-bold tracking-widest break-all
                ${classicalProgress === 100 ? 'text-red-400' : 'text-green-400'}`}>
                {classicalKey}
              </p>
              {classicalProgress === 100 && (
                <div className="absolute inset-0 bg-red-500/10 flex items-center justify-center backdrop-blur-[2px]">
                  <span className="text-2xl font-black text-red-500 tracking-[0.5em] uppercase px-4 py-2 border-4 border-red-500 bg-black/80 rotate-[-5deg]">Hacked</span>
                </div>
              )}
            </div>

            <div className="space-y-4">
              <div className="flex justify-between text-sm font-bold uppercase tracking-wider">
                <span className="text-gray-400">Decryption Progress</span>
                <span className={classicalProgress === 100 ? 'text-red-400' : 'text-blue-400'}>
                  {Math.floor(classicalProgress)}%
                </span>
              </div>
              <div className="h-4 bg-gray-900 rounded-full overflow-hidden border border-gray-700 p-0.5">
                <div 
                  className={`h-full rounded-full transition-all duration-75 relative
                    ${classicalProgress === 100 ? 'bg-red-500' : 'bg-gradient-to-r from-blue-600 to-blue-400'}`}
                  style={{ width: `${classicalProgress}%` }}
                >
                  {classicalProgress > 0 && classicalProgress < 100 && (
                    <div className="absolute right-0 top-0 bottom-0 w-8 bg-gradient-to-r from-transparent to-white opacity-50 animate-pulse"></div>
                  )}
                </div>
              </div>
              
              <div className="bg-gray-800/80 rounded-lg p-4 border border-gray-700">
                 <p className="text-xs text-gray-400 mb-1 uppercase tracking-widest font-bold">Estimated Time to Break</p>
                 <p className={`text-2xl font-bold ${classicalProgress === 100 ? 'text-red-400' : 'text-white'}`}>
                   {classicalProgress === 100 ? '0 Hours' : '4-8 Hours'}
                 </p>
              </div>
            </div>
          </div>

          {/* RIGHT: PQC ML-KEM */}
          <div className={`rounded-3xl p-8 border backdrop-blur-md shadow-2xl transition-all duration-500
            ${pqcTime > 0 ? 'bg-quantum-900/10 border-quantum-500/30' : 'bg-gray-800/40 border-gray-700'}`}>
            <div className="flex justify-between items-start mb-6">
               <div>
                <h2 className="text-2xl font-bold mb-1 flex items-center text-quantum-100">
                  QuMail PQC Server
                </h2>
                <p className="text-sm text-quantum-400/80">Target: ML-KEM-768 Lattice</p>
              </div>
              <span className={`px-4 py-1.5 rounded-full text-xs font-bold uppercase tracking-wider flex items-center
                ${pqcTime > 0 ? 'bg-quantum-500/20 text-quantum-400' : 'bg-gray-700 text-gray-300'}`}>
                <Lock className="w-3 h-3 mr-1"/>
                {pqcStatus}
              </span>
            </div>

            <div className="bg-black/50 rounded-xl p-6 font-mono text-sm border border-quantum-500/20 mb-8 shadow-inner overflow-hidden relative">
               <div className="absolute top-0 left-0 w-full h-1 bg-gradient-to-r from-transparent via-quantum-500 to-transparent opacity-50"></div>
              <p className="text-quantum-400/60 mb-2">Algorithm: Lattice Reduction</p>
              <p className="text-lg font-bold tracking-widest text-quantum-400 opacity-80 break-all leading-tight">
                {pqcKey}
              </p>
            </div>

            <div className="space-y-4">
              <div className="flex justify-between text-sm font-bold uppercase tracking-wider">
                <span className="text-gray-400">Decryption Progress</span>
                <span className="text-quantum-400">
                  {pqcProgress.toFixed(6)}%
                </span>
              </div>
              <div className="h-4 bg-gray-900 rounded-full overflow-hidden border border-gray-700 p-0.5">
                <div 
                  className="h-full rounded-full bg-gradient-to-r from-quantum-600 to-quantum-400 transition-all duration-75 relative"
                  style={{ width: `${Math.max(pqcProgress * 1000, 2)}%` }} // Give it a tiny visual width so it's not entirely invisible
                ></div>
              </div>

               <div className="bg-gray-800/80 rounded-lg p-4 border border-gray-700 relative overflow-hidden">
                 {/* Subtle matrix-like animated background here if desired, using basic CSS */}
                 <div className="absolute inset-0 bg-[url('data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAGXRFWHRTb2Z0d2FyZQBBZG9iZSBJbWFnZVJlYWR5ccllPAAAABZJREFUeNpi2r9//38bIxsTCAAEGAAACwIDC6D6XQAAAABJRU5ErkJggg==')] opacity-10"></div>
                 <div className="relative z-10">
                   <p className="text-xs text-gray-400 mb-1 uppercase tracking-widest font-bold">Estimated Time to Break</p>
                   <p className="text-2xl font-bold text-quantum-300">
                     {pqcTime === 0 ? '> 300,000,000,000 Years' : `${formatNumber(pqcTime)} Years`}
                   </p>
                 </div>
              </div>
            </div>
          </div>

        </div>
        
        {/* Footer info */}
        <div className="mt-10 text-center text-sm text-gray-500 p-6 bg-gray-900/40 rounded-xl border border-gray-800">
           <p className="max-w-3xl mx-auto leading-relaxed">
             <strong>Simulation Context:</strong> This simulation illustrates the threat of Cryptographically Relevant Quantum Computers (CRQCs). 
             While classical encryption (RSA/ECC) can be reliably compromised in hours using Shor&apos;s Algorithm running on roughly 4,000 logical qubits, 
             the math securing ML-KEM (Learning With Errors over lattices) offers no such computational shortcut, rendering it secure for durations far exceeding the lifespan of the known universe.
           </p>
        </div>
      </div>
      </div>
    </div>
  );
}

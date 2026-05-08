"use client";
import { useState } from "react";

interface Props {
  onConnect?: (address: string) => void;
}

export default function WalletConnect({ onConnect }: Props) {
  const [address, setAddress] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  async function connect() {
    setLoading(true);
    try {
      // Freighter wallet integration stub
      const mockAddress = "GXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX";
      setAddress(mockAddress);
      onConnect?.(mockAddress);
    } finally {
      setLoading(false);
    }
  }

  if (address) {
    return (
      <div className="flex items-center gap-2 bg-gray-800 px-4 py-2 rounded-lg">
        <span className="w-2 h-2 bg-green-400 rounded-full" />
        <span className="text-sm font-mono">{address.slice(0, 8)}…{address.slice(-4)}</span>
      </div>
    );
  }

  return (
    <button
      onClick={connect}
      disabled={loading}
      className="bg-indigo-600 hover:bg-indigo-500 disabled:opacity-50 px-4 py-2 rounded-lg font-semibold transition-colors"
    >
      {loading ? "Connecting…" : "Connect Wallet"}
    </button>
  );
}

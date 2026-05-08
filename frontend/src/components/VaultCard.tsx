interface VaultCardProps {
  balance: number;
  lockUntil: Date | null;
  totalDeposits: number;
}

export default function VaultCard({ balance, lockUntil, totalDeposits }: VaultCardProps) {
  const locked = lockUntil && lockUntil > new Date();

  return (
    <div className="bg-gray-800 rounded-xl p-6 space-y-4 border border-gray-700">
      <h2 className="text-lg font-semibold text-indigo-400">My Vault</h2>
      <div className="grid grid-cols-2 gap-4">
        <Stat label="Balance" value={`${balance.toLocaleString()} XLM`} />
        <Stat label="Total Deposits" value={`${totalDeposits.toLocaleString()} XLM`} />
      </div>
      <div className="text-sm text-gray-400">
        {locked ? (
          <span className="text-yellow-400">🔒 Locked until {lockUntil.toLocaleDateString()}</span>
        ) : (
          <span className="text-green-400">✓ Funds available</span>
        )}
      </div>
    </div>
  );
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <p className="text-xs text-gray-500 uppercase tracking-wide">{label}</p>
      <p className="text-xl font-bold">{value}</p>
    </div>
  );
}

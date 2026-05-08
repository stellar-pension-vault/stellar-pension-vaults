import Link from "next/link";
import WalletConnect from "@/components/WalletConnect";

export default function HomePage() {
  return (
    <div className="min-h-screen flex flex-col">
      <header className="border-b border-gray-800 px-6 py-4 flex justify-between items-center">
        <h1 className="text-2xl font-bold text-indigo-400">Stellar Pension Vaults</h1>
        <WalletConnect />
      </header>

      <main className="flex-1 flex flex-col items-center justify-center px-6 text-center">
        <h2 className="text-5xl font-bold mb-4">Decentralized Pension Vaults</h2>
        <p className="text-xl text-gray-400 mb-8 max-w-2xl">
          Time-locked savings with automated RWA allocation, yield compounding, and DAO governance on Stellar.
        </p>
        <div className="flex gap-4">
          <Link
            href="/dashboard"
            className="bg-indigo-600 hover:bg-indigo-500 px-6 py-3 rounded-lg font-semibold transition-colors"
          >
            Launch App
          </Link>
          <a
            href="https://stellar.org"
            target="_blank"
            rel="noopener noreferrer"
            className="bg-gray-800 hover:bg-gray-700 px-6 py-3 rounded-lg font-semibold transition-colors"
          >
            Learn More
          </a>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mt-16 max-w-4xl">
          <Feature title="Time-Locked Savings" desc="Secure your funds with customizable lock periods" />
          <Feature title="RWA Allocation" desc="Automated allocation to real-world assets" />
          <Feature title="DAO Governance" desc="Community-driven vault parameter decisions" />
        </div>
      </main>
    </div>
  );
}

function Feature({ title, desc }: { title: string; desc: string }) {
  return (
    <div className="bg-gray-800 rounded-xl p-6 border border-gray-700">
      <h3 className="font-semibold text-lg mb-2">{title}</h3>
      <p className="text-sm text-gray-400">{desc}</p>
    </div>
  );
}

"use client";
import { useState } from "react";
import Link from "next/link";
import WalletConnect from "@/components/WalletConnect";
import VaultCard from "@/components/VaultCard";
import DepositForm from "@/components/DepositForm";
import ProposalList, { Proposal } from "@/components/ProposalList";

export default function DashboardPage() {
  const [balance, setBalance] = useState(0);
  const [totalDeposits, setTotalDeposits] = useState(0);
  const [lockUntil, setLockUntil] = useState<Date | null>(null);
  const [proposals] = useState<Proposal[]>([
    { id: 0, description: "Increase min lock period to 180 days", votesFor: 12, votesAgainst: 3, executed: false },
  ]);

  function handleDeposit(amount: number, lockDays: number) {
    setBalance((prev) => prev + amount);
    setTotalDeposits((prev) => prev + amount);
    const lockDate = new Date();
    lockDate.setDate(lockDate.getDate() + lockDays);
    setLockUntil(lockDate);
  }

  function handleVote(id: number, support: boolean) {
    console.log(`Voted ${support ? "for" : "against"} proposal ${id}`);
  }

  return (
    <div className="min-h-screen flex flex-col">
      <header className="border-b border-gray-800 px-6 py-4 flex justify-between items-center">
        <Link href="/" className="text-2xl font-bold text-indigo-400">
          Stellar Pension Vaults
        </Link>
        <WalletConnect />
      </header>

      <main className="flex-1 px-6 py-8 max-w-6xl mx-auto w-full">
        <h1 className="text-3xl font-bold mb-8">Dashboard</h1>

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-6 mb-8">
          <VaultCard balance={balance} lockUntil={lockUntil} totalDeposits={totalDeposits} />
          <DepositForm onDeposit={handleDeposit} />
        </div>

        <section className="bg-gray-800 rounded-xl p-6 border border-gray-700">
          <h2 className="text-lg font-semibold text-indigo-400 mb-4">Governance Proposals</h2>
          <ProposalList proposals={proposals} onVote={handleVote} />
        </section>
      </main>
    </div>
  );
}

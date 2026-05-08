"use client";
import { useState } from "react";

interface Props {
  onDeposit?: (amount: number, lockDays: number) => void;
}

export default function DepositForm({ onDeposit }: Props) {
  const [amount, setAmount] = useState("");
  const [lockDays, setLockDays] = useState("365");

  function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    onDeposit?.(Number(amount), Number(lockDays));
    setAmount("");
  }

  return (
    <form onSubmit={handleSubmit} className="bg-gray-800 rounded-xl p-6 space-y-4 border border-gray-700">
      <h2 className="text-lg font-semibold text-indigo-400">Deposit</h2>
      <div>
        <label className="block text-sm text-gray-400 mb-1">Amount (XLM)</label>
        <input
          type="number"
          min="1"
          value={amount}
          onChange={(e) => setAmount(e.target.value)}
          className="w-full bg-gray-900 border border-gray-600 rounded-lg px-3 py-2 focus:outline-none focus:border-indigo-500"
          placeholder="0"
          required
        />
      </div>
      <div>
        <label className="block text-sm text-gray-400 mb-1">Lock Period (days)</label>
        <input
          type="number"
          min="1"
          value={lockDays}
          onChange={(e) => setLockDays(e.target.value)}
          className="w-full bg-gray-900 border border-gray-600 rounded-lg px-3 py-2 focus:outline-none focus:border-indigo-500"
          required
        />
      </div>
      <button
        type="submit"
        className="w-full bg-indigo-600 hover:bg-indigo-500 py-2 rounded-lg font-semibold transition-colors"
      >
        Deposit
      </button>
    </form>
  );
}

export interface Proposal {
  id: number;
  description: string;
  votesFor: number;
  votesAgainst: number;
  executed: boolean;
}

interface Props {
  proposals: Proposal[];
  onVote?: (id: number, support: boolean) => void;
}

export default function ProposalList({ proposals, onVote }: Props) {
  if (proposals.length === 0) {
    return <p className="text-gray-500 text-sm">No proposals yet.</p>;
  }

  return (
    <ul className="space-y-4">
      {proposals.map((p) => (
        <li key={p.id} className="bg-gray-800 rounded-xl p-4 border border-gray-700">
          <p className="font-medium mb-2">{p.description}</p>
          <div className="flex gap-4 text-sm text-gray-400 mb-3">
            <span className="text-green-400">👍 {p.votesFor}</span>
            <span className="text-red-400">👎 {p.votesAgainst}</span>
            {p.executed && <span className="text-yellow-400">✓ Executed</span>}
          </div>
          {!p.executed && onVote && (
            <div className="flex gap-2">
              <button
                onClick={() => onVote(p.id, true)}
                className="bg-green-700 hover:bg-green-600 px-3 py-1 rounded text-sm transition-colors"
              >
                For
              </button>
              <button
                onClick={() => onVote(p.id, false)}
                className="bg-red-700 hover:bg-red-600 px-3 py-1 rounded text-sm transition-colors"
              >
                Against
              </button>
            </div>
          )}
        </li>
      ))}
    </ul>
  );
}

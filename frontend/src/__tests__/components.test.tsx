import { render, screen, fireEvent } from "@testing-library/react";
import "@testing-library/jest-dom";
import VaultCard from "@/components/VaultCard";
import DepositForm from "@/components/DepositForm";
import ProposalList from "@/components/ProposalList";

describe("VaultCard", () => {
  it("renders balance and total deposits", () => {
    render(<VaultCard balance={1000} lockUntil={null} totalDeposits={5000} />);
    expect(screen.getByText("1,000 XLM")).toBeInTheDocument();
    expect(screen.getByText("5,000 XLM")).toBeInTheDocument();
    expect(screen.getByText("✓ Funds available")).toBeInTheDocument();
  });

  it("shows locked state when lockUntil is in the future", () => {
    const future = new Date(Date.now() + 86400_000);
    render(<VaultCard balance={0} lockUntil={future} totalDeposits={0} />);
    expect(screen.getByText(/Locked until/)).toBeInTheDocument();
  });
});

describe("DepositForm", () => {
  it("calls onDeposit with correct values", () => {
    const onDeposit = jest.fn();
    render(<DepositForm onDeposit={onDeposit} />);
    fireEvent.change(screen.getByPlaceholderText("0"), { target: { value: "500" } });
    fireEvent.submit(screen.getByRole("button", { name: /deposit/i }));
    expect(onDeposit).toHaveBeenCalledWith(500, 365);
  });
});

describe("ProposalList", () => {
  it("shows empty state", () => {
    render(<ProposalList proposals={[]} />);
    expect(screen.getByText("No proposals yet.")).toBeInTheDocument();
  });

  it("renders proposals and vote buttons", () => {
    const proposals = [
      { id: 0, description: "Test proposal", votesFor: 5, votesAgainst: 2, executed: false },
    ];
    const onVote = jest.fn();
    render(<ProposalList proposals={proposals} onVote={onVote} />);
    expect(screen.getByText("Test proposal")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /for/i }));
    expect(onVote).toHaveBeenCalledWith(0, true);
  });
});

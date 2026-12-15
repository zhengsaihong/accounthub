import type { Account, SortPreference, UsageStats } from "./types";

export function searchAccounts(query: string, accounts: Account[]): Account[] {
  const trimmed = query.trim();
  if (!trimmed) return accounts;
  const results = accounts.filter((account) => matchesQuery(trimmed, account.searchText));
  const exact = results.filter((account) => matchesEmail(trimmed, account));
  const others = results.filter((account) => !matchesEmail(trimmed, account));
  return [...exact, ...others];
}

function matchesEmail(query: string, account: Account): boolean {
  return !!account.email && account.email.localeCompare(query, undefined, { sensitivity: "accent" }) === 0;
}

function matchesQuery(query: string, text: string): boolean {
  if (text.toLocaleLowerCase().includes(query.toLocaleLowerCase())) return true;
  const needle = query.toLocaleLowerCase();
  let index = 0;
  for (const char of text.toLocaleLowerCase()) {
    if (char === needle[index]) index += 1;
    if (index === needle.length) return true;
  }
  return index === needle.length;
}

export function sortAccounts(
  accounts: Account[],
  preference: SortPreference,
  usage: UsageStats,
): Account[] {
  const sorted = [...accounts];
  sorted.sort((first, second) => {
    if (preference === "frequency") {
      const diff = count(usage, second.id) - count(usage, first.id);
      if (diff !== 0) return diff;
    } else if (preference === "recent") {
      const firstDate = usage.lastLaunched[first.id];
      const secondDate = usage.lastLaunched[second.id];
      if (firstDate && secondDate && firstDate !== secondDate) return secondDate - firstDate;
      if (firstDate && !secondDate) return -1;
      if (!firstDate && secondDate) return 1;
    }
    return compareEmail(first, second);
  });
  return sorted;
}

function count(usage: UsageStats, id: string): number {
  return usage.launchCounts[id] ?? 0;
}

function compareEmail(first: Account, second: Account): number {
  const firstEmail = first.email ?? "";
  const secondEmail = second.email ?? "";
  if ((firstEmail === "") !== (secondEmail === "")) return firstEmail === "" ? 1 : -1;
  const order = firstEmail.localeCompare(secondEmail, undefined, { sensitivity: "accent" });
  if (order !== 0) return order;
  return first.id < second.id ? -1 : first.id > second.id ? 1 : 0;
}

export function singleLaunchTarget(query: string, matches: Account[]): Account | null {
  const trimmed = query.trim();
  if (!trimmed) return null;
  const exact = matches.filter((account) => matchesEmail(trimmed, account));
  const candidates = exact.length > 0 ? exact : matches;
  return candidates.length === 1 ? candidates[0] : null;
}

import type { Account } from "$lib/model/types";
import { shortDate } from "$lib/utils/format";

export function accountLastSyncLabel(account: Account) {
  return account.lastSyncAt ? shortDate(account.lastSyncAt) : "Never synced";
}

export function accountSessionLabel(account: Account) {
  return account.hasSession ? "Session saved" : "Sign in on next sync";
}

export function accountEnabledLabel(account: Account) {
  return account.enabled ? "Enabled" : "Disabled";
}

export function enabledAccountCount(accounts: Account[]) {
  return accounts.filter((account) => account.enabled).length;
}

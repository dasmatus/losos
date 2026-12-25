/* Made by scripts/graph.ts from backend/graphql/backup.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Backup, BackupRun, BackupTargetBought, BackupTargetBoughtInput, BackupTargetForget, BackupTargetInput, EraseCancel, EraseStart, EraseStartInput, GetRecoveryCode, PostBackupRestore, PostBackupRestoreInput, PostBackupTarget } from "./backup-types";

/** The backup bucket without its secret, the last backup, the job running now and any erase under way. */
export function backupStatus<T = Backup>(options: AskOptions = {}): Promise<T> {
  return box.ask("backupStatus", "query backupStatus { backupStatus { target { endpoint bucket prefix region accessKeyId hasSecret storageClass bought { order edge } } last { time snapshot files bytes } job { kind job state startedAt finishedAt message unknownPolls } erase { phase backup startedAt deadline secondsLeft job cancellable message outside { hadEdge domainsRemoved listingsClosed leftEdge problems erasedAt } } lastErase { hadEdge domainsRemoved listingsClosed leftEdge problems erasedAt } graceSeconds } }", {}, options);
}

/** Shows the recovery code. */
export function recoveryCode<T = GetRecoveryCode>(options: AskOptions = {}): Promise<T> {
  return box.ask("recoveryCode", "query recoveryCode { recoveryCode { code minted } }", {}, options);
}

/** Sets the bucket backups go to, with its secret key. It replaces the whole target. */
export function backupTargetSet<T = PostBackupTarget>(given: { input: BackupTargetInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("backupTargetSet", "mutation backupTargetSet($input: BackupTargetInput!) { backupTargetSet(input: $input) { target { endpoint bucket prefix region accessKeyId hasSecret storageClass bought { order edge } } } }", given, options);
}

/** Forget the backup bucket. The backups in it stay. */
export function backupTargetForget<T = BackupTargetForget>(options: AskOptions = {}): Promise<T> {
  return box.ask("backupTargetForget", "mutation backupTargetForget { backupTargetForget { target { endpoint bucket prefix region accessKeyId hasSecret storageClass bought { order edge } } } }", {}, options);
}

/** Back up to storage this box bought on the mesh. */
export function backupTargetBought<T = BackupTargetBought>(given: { input: BackupTargetBoughtInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("backupTargetBought", "mutation backupTargetBought($input: BackupTargetBoughtInput!) { backupTargetBought(input: $input) { target { endpoint bucket prefix region accessKeyId hasSecret storageClass bought { order edge } } keyed } }", given, options);
}

/** Back the box up now. */
export function backupRun<T = BackupRun>(options: AskOptions = {}): Promise<T> {
  return box.ask("backupRun", "mutation backupRun { backupRun { job } }", {}, options);
}

/** Restores the backup, opened with the recovery code. */
export function backupRestore<T = PostBackupRestore>(given: { input: PostBackupRestoreInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("backupRestore", "mutation backupRestore($input: PostBackupRestoreInput!) { backupRestore(input: $input) { job } }", given, options);
}

/** Start erasing the whole box, with or without a last backup. */
export function eraseStart<T = EraseStart>(given: { input: EraseStartInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("eraseStart", "mutation eraseStart($input: EraseStartInput!) { eraseStart(input: $input) { erase { phase backup startedAt deadline secondsLeft job cancellable message outside { hadEdge domainsRemoved listingsClosed leftEdge problems erasedAt } } } }", given, options);
}

/** Stop an erase before it reaches the edge. */
export function eraseCancel<T = EraseCancel>(options: AskOptions = {}): Promise<T> {
  return box.ask("eraseCancel", "mutation eraseCancel { eraseCancel { erase { phase backup startedAt deadline secondsLeft job cancellable message outside { hadEdge domainsRemoved listingsClosed leftEdge problems erasedAt } } } }", {}, options);
}

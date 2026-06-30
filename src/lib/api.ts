import { invoke } from '@tauri-apps/api/core';
import type {
  AppStatus,
  AuditEvent,
  PasswordAnalysis,
  PasswordOptions,
  SecurityReport,
  SessionInfo,
  VaultItemFull,
  VaultItemInput,
  VaultItemSummary,
} from './types';

export const api = {
  status: () => invoke<AppStatus>('app_status'),
  setup: (masterPassword: string) => invoke<AppStatus>('setup_vault', { masterPassword }),
  unlock: (masterPassword: string) => invoke<SessionInfo>('unlock_vault', { masterPassword }),
  lock: () => invoke<void>('lock_vault'),
  listItems: () => invoke<VaultItemSummary[]>('list_items'),
  createItem: (input: VaultItemInput) => invoke<VaultItemSummary>('create_item', { input }),
  updateItem: (id: number, input: VaultItemInput) => invoke<VaultItemSummary>('update_item', { id, input }),
  deleteItem: (id: number) => invoke<void>('delete_item', { id }),
  revealItem: (id: number) => invoke<VaultItemFull>('reveal_item', { id }),
  securityReport: () => invoke<SecurityReport>('security_report'),
  listAuditEvents: (limit = 30) => invoke<AuditEvent[]>('list_audit_events', { limit }),
  changeMasterPassword: (currentPassword: string, newPassword: string) =>
    invoke<SessionInfo>('change_master_password', { currentPassword, newPassword }),
  exportEncryptedBackup: () => invoke<string>('export_encrypted_backup'),
  compactDatabase: () => invoke<void>('compact_database'),
  databasePath: () => invoke<string>('database_path'),
  generatePassword: (options: PasswordOptions) => invoke<string>('generate_password', { options }),
  analyzePassword: (password: string) => invoke<PasswordAnalysis>('analyze_password', { password }),
};

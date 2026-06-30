export type AppStatus = {
  setupRequired: boolean;
  unlocked: boolean;
  itemCount: number;
  version: string;
  dbPath: string;
};

export type SessionInfo = {
  unlocked: boolean;
  itemCount: number;
};

export type VaultItemSummary = {
  id: number;
  title: string;
  itemType: string;
  username?: string | null;
  url?: string | null;
  notes?: string | null;
  tags: string[];
  favorite: boolean;
  expiresAt?: string | null;
  createdAt: string;
  updatedAt: string;
  strengthScore: number;
};

export type VaultItemFull = VaultItemSummary & {
  secret: string;
};

export type VaultItemInput = {
  title: string;
  itemType: string;
  username?: string;
  secret: string;
  url?: string;
  notes?: string;
  tags: string[];
  favorite: boolean;
  expiresAt?: string;
};

export type PasswordOptions = {
  length: number;
  lowercase: boolean;
  uppercase: boolean;
  numbers: boolean;
  symbols: boolean;
};

export type PasswordAnalysis = {
  score: number;
  label: string;
  suggestions: string[];
};

export type SecurityReport = {
  itemCount: number;
  weakCount: number;
  reusedCount: number;
  expiredCount: number;
  averageScore: number;
  securityScore: number;
  recommendations: string[];
};

export type AuditEvent = {
  id: number;
  action: string;
  detail?: string | null;
  createdAt: string;
};

export type ThemeMode = 'dark' | 'light';
export type LanguageCode = 'tr' | 'en';
export type ActiveView = 'vault' | 'security' | 'settings';

<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from './lib/api';
  import vaultHero from './assets/vault-hero.svg';
  import type {
    ActiveView,
    AppStatus,
    AuditEvent,
    LanguageCode,
    PasswordAnalysis,
    PasswordOptions,
    SecurityReport,
    ThemeMode,
    VaultItemFull,
    VaultItemInput,
    VaultItemSummary,
  } from './lib/types';

  const itemTypes: Record<string, { tr: string; en: string; icon: string }> = {
    login: { tr: 'Parola', en: 'Login', icon: '⌁' },
    api_key: { tr: 'API anahtarı', en: 'API key', icon: '◆' },
    secure_note: { tr: 'Güvenli not', en: 'Secure note', icon: '✦' },
    card: { tr: 'Kart bilgisi', en: 'Payment card', icon: '◈' },
    server: { tr: 'Sunucu', en: 'Server', icon: '⬡' },
    license: { tr: 'Lisans', en: 'License', icon: '◇' },
    recovery_code: { tr: 'Kurtarma kodu', en: 'Recovery code', icon: '✧' },
  };

  const copyClearAfterMs = 20_000;
  const revealTimeoutMs = 30_000;

  const dictionary = {
    tr: {
      createTitle: 'Yeni güvenli kasa oluştur',
      unlockTitle: 'Kasanın kilidini aç',
      heroTitle: 'Parolaların kara kutuda saklansın.',
      heroText: 'Rust backend, AES-256-GCM kayıt şifreleme, Argon2id ana parola doğrulama ve yerel SQLite kasası.',
      masterPassword: 'Ana parola',
      confirmPassword: 'Ana parola tekrar',
      createVault: 'Kasayı oluştur',
      unlock: 'Kilidi aç',
      minPassword: 'Ana parola en az 12 karakter olmalı.',
      mismatch: 'Ana parola tekrarı uyuşmuyor.',
      unlocked: 'Kasa açıldı.',
      created: 'Kasa oluşturuldu ve kilidi açıldı.',
      locked: 'Kasa kilitlendi.',
      vault: 'Kasa',
      security: 'Güvenlik',
      settings: 'Ayarlar',
      search: 'Kayıt ara, etiket veya URL yaz...',
      all: 'Tümü',
      favorites: 'Favoriler',
      weak: 'Zayıf',
      expired: 'Süresi geçmiş',
      autoLock: 'Otomatik kilit',
      lock: 'Kilitle',
      newItem: 'Yeni kayıt',
      editItem: 'Kaydı düzenle',
      selectedItem: 'Seçili kayıt',
      title: 'Başlık',
      type: 'Tür',
      username: 'Kullanıcı adı / e-posta',
      url: 'URL',
      secret: 'Gizli alan',
      notes: 'Notlar',
      tags: 'Etiketler',
      expiresAt: 'Rotasyon tarihi',
      favorite: 'Favori',
      generate: 'Üret',
      save: 'Kaydet',
      update: 'Güncelle',
      cancel: 'Vazgeç',
      delete: 'Sil',
      edit: 'Düzenle',
      reveal: 'Göster',
      hide: 'Gizle',
      copy: 'Kopyala',
      open: 'Aç',
      empty: 'Henüz kayıt yok.',
      chooseItem: 'Soldan bir kayıt seç veya yeni kayıt oluştur.',
      required: 'Başlık ve gizli alan zorunlu.',
      saved: 'Kayıt oluşturuldu.',
      updated: 'Kayıt güncellendi.',
      removed: 'Kayıt silindi.',
      copied: 'Gizli metin kopyalandı. Clipboard 20 saniye sonra temizlenecek.',
      generator: 'Parola üretici',
      length: 'Uzunluk',
      lowercase: 'küçük',
      uppercase: 'büyük',
      numbers: 'sayı',
      symbols: 'sembol',
      securityCenter: 'Güvenlik merkezi',
      securityScore: 'Kasa skoru',
      averageScore: 'Ortalama parola skoru',
      reused: 'Tekrar kullanılan',
      audit: 'Denetim günlüğü',
      backup: 'Şifreli yedek',
      exportBackup: 'Şifreli yedeği oluştur',
      copyBackup: 'Yedeği kopyala',
      changeMaster: 'Ana parolayı değiştir',
      currentPassword: 'Mevcut ana parola',
      newPassword: 'Yeni ana parola',
      repeatNewPassword: 'Yeni ana parola tekrar',
      change: 'Değiştir',
      changed: 'Ana parola değiştirildi ve tüm kayıtlar yeniden şifrelendi.',
      compactDb: 'Veritabanını sıkıştır',
      compacted: 'SQLite WAL temizlendi ve veritabanı sıkıştırıldı.',
      theme: 'Tema',
      language: 'Dil',
      light: 'Açık',
      dark: 'Koyu',
      dbPath: 'Veritabanı yolu',
      shortcutTitle: 'Kısayollar',
      featureMenu: 'Özellik menüsü',
      blackBox: 'Kara kutu kasası',
      allBoxes: 'Tüm kara kutular',
      suggestedPassword: 'Önerilen otomatik parola',
      useSuggestion: 'Bu parolayı kullan',
      hideTools: 'Araçları gizle',
      showTools: 'Araçları aç',
      templates: 'Hızlı şablonlar',
      privacyMode: 'Gizlilik modu',
      rotationPlanner: 'Rotasyon planlayıcı',
      copyUsername: 'Kullanıcıyı kopyala',
      passwordHealth: 'Parola sağlığı',
      securityNote: 'Not: Hiçbir uygulama mutlak kırılmaz değildir. Bu sürüm güçlü kriptografik katmanlar kullanır; üretim kullanımı için bağımsız güvenlik denetimi gerekir.',
    },
    en: {
      createTitle: 'Create a secure vault',
      unlockTitle: 'Unlock your vault',
      heroTitle: 'Keep your secrets inside a black box.',
      heroText: 'Rust backend, AES-256-GCM item encryption, Argon2id master verification and local SQLite storage.',
      masterPassword: 'Master password',
      confirmPassword: 'Repeat master password',
      createVault: 'Create vault',
      unlock: 'Unlock',
      minPassword: 'Master password must be at least 12 characters.',
      mismatch: 'Master password confirmation does not match.',
      unlocked: 'Vault unlocked.',
      created: 'Vault created and unlocked.',
      locked: 'Vault locked.',
      vault: 'Vault',
      security: 'Security',
      settings: 'Settings',
      search: 'Search title, tag or URL...',
      all: 'All',
      favorites: 'Favorites',
      weak: 'Weak',
      expired: 'Expired',
      autoLock: 'Auto lock',
      lock: 'Lock',
      newItem: 'New item',
      editItem: 'Edit item',
      selectedItem: 'Selected item',
      title: 'Title',
      type: 'Type',
      username: 'Username / email',
      url: 'URL',
      secret: 'Secret',
      notes: 'Notes',
      tags: 'Tags',
      expiresAt: 'Rotation date',
      favorite: 'Favorite',
      generate: 'Generate',
      save: 'Save',
      update: 'Update',
      cancel: 'Cancel',
      delete: 'Delete',
      edit: 'Edit',
      reveal: 'Reveal',
      hide: 'Hide',
      copy: 'Copy',
      open: 'Open',
      empty: 'No items yet.',
      chooseItem: 'Select an item on the left or create a new one.',
      required: 'Title and secret are required.',
      saved: 'Item created.',
      updated: 'Item updated.',
      removed: 'Item deleted.',
      copied: 'Secret copied. Clipboard will be cleared in 20 seconds.',
      generator: 'Password generator',
      length: 'Length',
      lowercase: 'lower',
      uppercase: 'upper',
      numbers: 'numbers',
      symbols: 'symbols',
      securityCenter: 'Security center',
      securityScore: 'Vault score',
      averageScore: 'Average password score',
      reused: 'Reused',
      audit: 'Audit log',
      backup: 'Encrypted backup',
      exportBackup: 'Create encrypted backup',
      copyBackup: 'Copy backup',
      changeMaster: 'Change master password',
      currentPassword: 'Current master password',
      newPassword: 'New master password',
      repeatNewPassword: 'Repeat new master password',
      change: 'Change',
      changed: 'Master password changed and all records were re-encrypted.',
      compactDb: 'Compact database',
      compacted: 'SQLite WAL cleared and database compacted.',
      theme: 'Theme',
      language: 'Language',
      light: 'Light',
      dark: 'Dark',
      dbPath: 'Database path',
      shortcutTitle: 'Shortcuts',
      featureMenu: 'Feature menu',
      blackBox: 'Black box vault',
      allBoxes: 'All black boxes',
      suggestedPassword: 'Suggested auto password',
      useSuggestion: 'Use this password',
      hideTools: 'Hide tools',
      showTools: 'Open tools',
      templates: 'Quick templates',
      privacyMode: 'Privacy mode',
      rotationPlanner: 'Rotation planner',
      copyUsername: 'Copy username',
      passwordHealth: 'Password health',
      securityNote: 'Note: No application is absolutely unbreakable. This version uses strong cryptographic layers; production use requires an independent security review.',
    },
  } as const;

  let status: AppStatus | null = null;
  let items: VaultItemSummary[] = [];
  let selected: VaultItemSummary | null = null;
  let revealed: Record<number, string> = {};
  let revealTimers: Record<number, number> = {};
  let masterPassword = '';
  let confirmPassword = '';
  let error = '';
  let notice = '';
  let loading = true;
  let copiedUntil = '';
  let autoLockMinutes = 5;
  let lastActivityAt = Date.now();
  let editingId: number | null = null;
  let analysis: PasswordAnalysis | null = null;
  let activeView: ActiveView = 'vault';
  let theme: ThemeMode = 'dark';
  let language: LanguageCode = 'tr';
  let searchQuery = '';
  let filterMode: 'all' | 'favorites' | 'weak' | 'expired' = 'all';
  let securityReport: SecurityReport | null = null;
  let auditEvents: AuditEvent[] = [];
  let backupJson = '';
  let secretInputVisible = false;
  let changeCurrentPassword = '';
  let changeNewPassword = '';
  let changeConfirmPassword = '';
  let preferencesReady = false;
  let menuOpen = false;
  let activeBoxFilter = 'all';
  let blackBoxInput = 'Main Black Box';
  let recommendedPassword = '';
  let suggestionVisible = false;
  let isSecretTyping = false;
  let privacyMode = false;
  let rotationDays = 90;
  let selectedTemplate = 'login';

  let draft: VaultItemInput = emptyDraft();
  let tagInput = '';

  let generator: PasswordOptions = {
    length: 24,
    lowercase: true,
    uppercase: true,
    numbers: true,
    symbols: true,
  };

  $: document.documentElement.dataset.theme = theme;
  $: document.documentElement.lang = language;
  $: if (preferencesReady && typeof localStorage !== 'undefined') {
    localStorage.setItem('vaultforge.theme', theme);
    localStorage.setItem('vaultforge.language', language);
    localStorage.setItem('vaultforge.autoLockMinutes', String(autoLockMinutes));
  }

  $: filteredItems = items.filter((item) => {
    const query = searchQuery.trim().toLowerCase();
    const haystack = [item.title, item.username, item.url, item.notes, item.itemType, ...item.tags]
      .filter(Boolean)
      .join(' ')
      .toLowerCase();
    const matchesQuery = !query || haystack.includes(query);
    const matchesBox = activeBoxFilter === 'all' || extractBoxName(item.tags) === activeBoxFilter;
    const matchesFilter =
      filterMode === 'all' ||
      (filterMode === 'favorites' && item.favorite) ||
      (filterMode === 'weak' && item.strengthScore < 60) ||
      (filterMode === 'expired' && isExpired(item.expiresAt));
    return matchesQuery && matchesFilter && matchesBox;
  });

  $: visibleScore = securityReport?.securityScore ?? 100;
  $: itemStats = {
    total: items.length,
    strong: items.filter((item) => item.strengthScore >= 85).length,
    weak: items.filter((item) => item.strengthScore < 60).length,
    favorites: items.filter((item) => item.favorite).length,
    boxes: new Set(items.map((item) => extractBoxName(item.tags))).size,
    rotationSoon: items.filter((item) => {
      const days = daysUntil(item.expiresAt);
      return days !== null && days >= 0 && days <= 14;
    }).length,
  };

  $: vaultBoxes = Array.from(new Set(items.map((item) => extractBoxName(item.tags))));

  $: vaultBoxStats = vaultBoxes.map((box) => ({
    name: box,
    count: items.filter((item) => extractBoxName(item.tags) === box).length,
    weak: items.filter((item) => extractBoxName(item.tags) === box && item.strengthScore < 60).length,
  }));

  function t(key: keyof typeof dictionary.tr) {
    return dictionary[language][key];
  }

  function emptyDraft(): VaultItemInput {
    return {
      title: '',
      itemType: 'login',
      username: '',
      secret: '',
      url: '',
      notes: '',
      tags: [],
      favorite: false,
      expiresAt: '',
    };
  }



  function extractBoxName(tags: string[] = []) {
    return tags.find((tag) => tag.startsWith('box:'))?.slice(4) || 'Main Black Box';
  }

  function cleanVisibleTags(tags: string[] = []) {
    return tags.filter((tag) => !tag.startsWith('box:'));
  }

  function displayTags(tags: string[] = []) {
    const visible = cleanVisibleTags(tags);
    return visible.length ? visible.join(', ') : '-';
  }

  function boxLabel(name: string) {
    if (name === 'Main Black Box') return language === 'tr' ? 'Ana Kara Kutu' : 'Main Black Box';
    return name;
  }

  function quickTemplate(type: string) {
    selectedTemplate = type;
    draft.itemType = type;
    if (!draft.title) {
      const map: Record<string, string> = {
        login: language === 'tr' ? 'Yeni giriş hesabı' : 'New login account',
        api_key: language === 'tr' ? 'Yeni API anahtarı' : 'New API key',
        secure_note: language === 'tr' ? 'Güvenli not' : 'Secure note',
        server: language === 'tr' ? 'Sunucu erişimi' : 'Server access',
        recovery_code: language === 'tr' ? 'Kurtarma kodları' : 'Recovery codes',
      };
      draft.title = map[type] ?? draft.title;
    }
    if (!blackBoxInput) blackBoxInput = 'Main Black Box';
    window.setTimeout(() => document.getElementById('secret-input')?.focus(), 80);
  }

  function setRotationPreset(days: number) {
    rotationDays = days;
    const date = new Date(Date.now() + days * 24 * 60 * 60 * 1000);
    draft.expiresAt = date.toISOString().slice(0, 10);
  }

  function daysUntil(value?: string | null) {
    if (!value) return null;
    const end = new Date(`${value}T00:00:00`).getTime();
    const start = new Date();
    start.setHours(0, 0, 0, 0);
    return Math.ceil((end - start.getTime()) / 86_400_000);
  }

  function activity() {
    lastActivityAt = Date.now();
  }

  function resetMessages() {
    error = '';
    notice = '';
    copiedUntil = '';
  }

  function isExpired(value?: string | null) {
    if (!value) return false;
    const today = new Date();
    today.setHours(0, 0, 0, 0);
    const date = new Date(`${value}T00:00:00`);
    return date < today;
  }

  function scoreClass(score: number) {
    if (score >= 85) return 'good';
    if (score >= 60) return 'warn';
    return 'bad';
  }

  function scoreLabel(score: number) {
    if (score >= 85) return language === 'tr' ? 'Güçlü' : 'Strong';
    if (score >= 60) return language === 'tr' ? 'Orta' : 'Medium';
    return language === 'tr' ? 'Zayıf' : 'Weak';
  }

  function typeLabel(type: string) {
    return itemTypes[type]?.[language] ?? type;
  }

  function formatDate(value?: string | null) {
    if (!value) return '-';
    try {
      return new Intl.DateTimeFormat(language === 'tr' ? 'tr-TR' : 'en-US', {
        dateStyle: 'medium',
        timeStyle: value.includes('T') ? 'short' : undefined,
      }).format(new Date(value.includes('T') ? value : `${value}T00:00:00`));
    } catch {
      return value;
    }
  }

  function scoreRingStyle(score: number) {
    return `--score:${score};`;
  }

  async function loadStatus() {
    loading = true;
    resetMessages();
    try {
      status = await api.status();
      if (status.unlocked) {
        await refreshEverything();
      }
    } catch (err) {
      error = String(err);
    } finally {
      loading = false;
    }
  }

  async function refreshEverything() {
    await refreshItems();
    await refreshSecurity();
    await refreshAudit();
  }

  async function refreshItems() {
    items = await api.listItems();
    if (items.length === 0) {
      selected = null;
      return;
    }
    if (!selected || !items.some((item) => item.id === selected?.id)) {
      selected = items[0];
    } else {
      selected = items.find((item) => item.id === selected?.id) ?? items[0];
    }
  }

  async function refreshSecurity() {
    try {
      securityReport = await api.securityReport();
    } catch {
      securityReport = null;
    }
  }

  async function refreshAudit() {
    try {
      auditEvents = await api.listAuditEvents(40);
    } catch {
      auditEvents = [];
    }
  }

  async function setupVault() {
    resetMessages();
    if (masterPassword.length < 12) {
      error = t('minPassword');
      return;
    }
    if (masterPassword !== confirmPassword) {
      error = t('mismatch');
      return;
    }
    try {
      status = await api.setup(masterPassword);
      masterPassword = '';
      confirmPassword = '';
      await refreshEverything();
      notice = t('created');
    } catch (err) {
      error = String(err);
    }
  }

  async function unlockVault() {
    resetMessages();
    try {
      await api.unlock(masterPassword);
      masterPassword = '';
      status = await api.status();
      await refreshEverything();
      notice = t('unlocked');
    } catch (err) {
      error = String(err);
    }
  }

  async function lockVault() {
    resetMessages();
    try {
      await api.lock();
    } finally {
      status = await api.status();
      selected = null;
      items = [];
      revealed = {};
      clearRevealTimers();
      draft = emptyDraft();
      editingId = null;
      securityReport = null;
      auditEvents = [];
      notice = t('locked');
    }
  }

  function clearRevealTimers() {
    Object.values(revealTimers).forEach((timer) => window.clearTimeout(timer));
    revealTimers = {};
  }

  function selectItem(item: VaultItemSummary) {
    selected = item;
    activity();
  }

  async function startEdit(item: VaultItemSummary) {
    resetMessages();
    try {
      const full = revealed[item.id]
        ? ({ ...item, secret: revealed[item.id] } as VaultItemFull)
        : await api.revealItem(item.id);
      editingId = item.id;
      draft = {
        title: full.title,
        itemType: full.itemType,
        username: full.username ?? '',
        secret: full.secret,
        url: full.url ?? '',
        notes: full.notes ?? '',
        tags: cleanVisibleTags(full.tags),
        favorite: full.favorite,
        expiresAt: full.expiresAt ?? '',
      };
      tagInput = cleanVisibleTags(full.tags).join(', ');
      blackBoxInput = extractBoxName(full.tags);
      analysis = await api.analyzePassword(full.secret);
    } catch (err) {
      error = String(err);
    }
  }

  function cancelEdit() {
    editingId = null;
    draft = emptyDraft();
    tagInput = '';
    analysis = null;
    secretInputVisible = false;
    suggestionVisible = false;
    recommendedPassword = '';
    blackBoxInput = 'Main Black Box';
  }

  function normalizeDraft(): VaultItemInput {
    return {
      ...draft,
      title: draft.title.trim(),
      itemType: draft.itemType,
      username: draft.username?.trim() ?? '',
      url: draft.url?.trim() ?? '',
      notes: draft.notes?.trim() ?? '',
      expiresAt: draft.expiresAt?.trim() ?? '',
      tags: [
        ...tagInput
          .split(',')
          .map((tag) => tag.trim())
          .filter(Boolean)
          .filter((tag) => !tag.startsWith('box:')),
        `box:${blackBoxInput.trim() || 'Main Black Box'}`,
      ],
    };
  }

  async function saveItem() {
    resetMessages();
    const input = normalizeDraft();
    if (!input.title || !input.secret) {
      error = t('required');
      return;
    }

    try {
      if (editingId) {
        await api.updateItem(editingId, input);
        notice = t('updated');
      } else {
        await api.createItem(input);
        notice = t('saved');
      }
      cancelEdit();
      await refreshEverything();
    } catch (err) {
      error = String(err);
    }
  }

  async function revealSecret(item: VaultItemSummary) {
    resetMessages();
    try {
      const full: VaultItemFull = await api.revealItem(item.id);
      revealed = { ...revealed, [item.id]: full.secret };
      if (revealTimers[item.id]) window.clearTimeout(revealTimers[item.id]);
      const timer = window.setTimeout(() => hideSecret(item.id), revealTimeoutMs);
      revealTimers = { ...revealTimers, [item.id]: timer };
      await refreshAudit();
    } catch (err) {
      error = String(err);
    }
  }

  function hideSecret(id: number) {
    const next = { ...revealed };
    delete next[id];
    revealed = next;
    if (revealTimers[id]) {
      window.clearTimeout(revealTimers[id]);
      const timers = { ...revealTimers };
      delete timers[id];
      revealTimers = timers;
    }
  }

  async function removeItem(item: VaultItemSummary) {
    resetMessages();
    try {
      await api.deleteItem(item.id);
      hideSecret(item.id);
      await refreshEverything();
      notice = t('removed');
    } catch (err) {
      error = String(err);
    }
  }

  async function toggleFavorite(item: VaultItemSummary) {
    resetMessages();
    try {
      const full = await api.revealItem(item.id);
      await api.updateItem(item.id, {
        title: full.title,
        itemType: full.itemType,
        username: full.username ?? '',
        secret: full.secret,
        url: full.url ?? '',
        notes: full.notes ?? '',
        tags: full.tags,
        favorite: !full.favorite,
        expiresAt: full.expiresAt ?? '',
      });
      await refreshEverything();
    } catch (err) {
      error = String(err);
    }
  }

  async function typeSecretIntoField(value: string) {
    isSecretTyping = true;
    draft.secret = '';
    secretInputVisible = true;
    analysis = null;
    for (const char of value) {
      draft.secret += char;
      await new Promise((resolve) => window.setTimeout(resolve, 10 + Math.random() * 16));
    }
    analysis = await api.analyzePassword(draft.secret);
    isSecretTyping = false;
  }

  async function fillGeneratedPassword() {
    resetMessages();
    try {
      const generated = await api.generatePassword(generator);
      await typeSecretIntoField(generated);
      recommendedPassword = generated;
    } catch (err) {
      error = String(err);
      isSecretTyping = false;
    }
  }

  async function preparePasswordSuggestion() {
    if (recommendedPassword) {
      suggestionVisible = true;
      return;
    }
    try {
      recommendedPassword = await api.generatePassword(generator);
      suggestionVisible = true;
    } catch (err) {
      error = String(err);
    }
  }

  async function applySuggestedPassword() {
    if (!recommendedPassword) await preparePasswordSuggestion();
    if (!recommendedPassword) return;
    suggestionVisible = false;
    await typeSecretIntoField(recommendedPassword);
  }

  async function analyzeCurrentSecret() {
    if (!draft.secret) {
      analysis = null;
      return;
    }
    analysis = await api.analyzePassword(draft.secret);
  }

  async function copyText(text: string, message: string = t('copied')) {
    resetMessages();
    try {
      await navigator.clipboard.writeText(text);
      const clearAt = new Date(Date.now() + copyClearAfterMs);
      copiedUntil = clearAt.toLocaleTimeString(language === 'tr' ? 'tr-TR' : 'en-US', {
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
      });
      notice = message;
      window.setTimeout(async () => {
        try {
          const current = await navigator.clipboard.readText();
          if (current === text) await navigator.clipboard.writeText('');
        } catch {
          await navigator.clipboard.writeText('');
        }
      }, copyClearAfterMs);
    } catch (err) {
      error = `Clipboard erişimi başarısız: ${String(err)}`;
    }
  }

  async function exportBackup() {
    resetMessages();
    try {
      backupJson = await api.exportEncryptedBackup();
      await refreshAudit();
    } catch (err) {
      error = String(err);
    }
  }

  async function copyBackup() {
    if (!backupJson) return;
    await copyText(backupJson, language === 'tr' ? 'Şifreli yedek panoya kopyalandı.' : 'Encrypted backup copied.');
  }

  async function compactDatabase() {
    resetMessages();
    try {
      await api.compactDatabase();
      await refreshAudit();
      notice = t('compacted');
    } catch (err) {
      error = String(err);
    }
  }

  async function changeMasterPassword() {
    resetMessages();
    if (changeNewPassword.length < 12) {
      error = t('minPassword');
      return;
    }
    if (changeNewPassword !== changeConfirmPassword) {
      error = t('mismatch');
      return;
    }
    try {
      await api.changeMasterPassword(changeCurrentPassword, changeNewPassword);
      changeCurrentPassword = '';
      changeNewPassword = '';
      changeConfirmPassword = '';
      await refreshEverything();
      notice = t('changed');
    } catch (err) {
      error = String(err);
    }
  }

  function handleGlobalKeydown(event: KeyboardEvent) {
    if (event.ctrlKey && event.key.toLowerCase() === 'l') {
      event.preventDefault();
      void lockVault();
    }
    if (event.ctrlKey && event.key.toLowerCase() === 'k') {
      event.preventDefault();
      menuOpen = !menuOpen;
    }
    if (event.ctrlKey && event.key.toLowerCase() === 'n') {
      event.preventDefault();
      activeView = 'vault';
      cancelEdit();
      selected = null;
      window.setTimeout(() => document.getElementById('title-input')?.focus(), 50);
    }
  }

  function handleSetupKeydown(event: KeyboardEvent) {
    if (event.key === 'Enter') void setupVault();
  }

  function handleUnlockKeydown(event: KeyboardEvent) {
    if (event.key === 'Enter') void unlockVault();
  }

  onMount(() => {
    const savedTheme = localStorage.getItem('vaultforge.theme') as ThemeMode | null;
    const savedLanguage = localStorage.getItem('vaultforge.language') as LanguageCode | null;
    const savedAutoLock = Number(localStorage.getItem('vaultforge.autoLockMinutes'));
    if (savedTheme === 'dark' || savedTheme === 'light') theme = savedTheme;
    if (savedLanguage === 'tr' || savedLanguage === 'en') language = savedLanguage;
    if ([1, 5, 15, 30, 60].includes(savedAutoLock)) autoLockMinutes = savedAutoLock;
    preferencesReady = true;

    void loadStatus();
    const events = ['mousemove', 'keydown', 'click', 'input', 'scroll'];
    events.forEach((event) => window.addEventListener(event, activity, { passive: true }));
    const timer = window.setInterval(async () => {
      if (status?.unlocked && Date.now() - lastActivityAt > autoLockMinutes * 60_000) {
        await lockVault();
      }
    }, 5_000);

    return () => {
      events.forEach((event) => window.removeEventListener(event, activity));
      window.clearInterval(timer);
      clearRevealTimers();
    };
  });
</script>

<svelte:window on:keydown={handleGlobalKeydown} />

{#if loading}
  <main class="vf-gate vf-aurora">
    <div class="vf-sky" aria-hidden="true"><span></span><span></span><span></span><span></span></div>
    <section class="vf-loader-card">
      <div class="vf-loader-ring"><span></span><span></span><span></span></div>
      <p>VaultForge</p>
      <small>{language === 'tr' ? 'Güvenli kasa hazırlanıyor' : 'Preparing secure vault'}</small>
    </section>
  </main>
{:else if !status}
  <main class="vf-gate vf-aurora">
    <section class="vf-auth-card vf-frost"><h2>VaultForge</h2><p>{error || 'Durum okunamadı.'}</p></section>
  </main>
{:else if status.setupRequired}
  <main class="vf-gate vf-aurora">
    <div class="vf-sky" aria-hidden="true"><span></span><span></span><span></span><span></span></div>
    <section class="vf-auth-shell">
      <div class="vf-auth-visual vf-frost">
        <div class="vf-orbit-scene">
          <img src={vaultHero} alt="VaultForge secure vault visual" />
          <i class="vf-node n1"></i><i class="vf-node n2"></i><i class="vf-node n3"></i>
        </div>
        <p class="vf-kicker">AES-256-GCM · Argon2id · SQLite</p>
        <h1>{t('heroTitle')}</h1>
        <p>{t('heroText')}</p>
        <div class="vf-auth-chips">
          <span>Zero plaintext</span><span>Local-first</span><span>Auto-lock</span>
        </div>
      </div>
      <form class="vf-auth-card vf-frost" on:submit|preventDefault={setupVault}>
        <div class="vf-auth-logo">VF</div>
        <p class="vf-kicker">{language === 'tr' ? 'İlk kurulum' : 'Initial setup'}</p>
        <h2>{t('createTitle')}</h2>
        <p class="vf-muted">{language === 'tr' ? 'Ana parolan düz metin saklanmaz. Unutursan şifreli kayıtlar kurtarılamaz.' : 'Your master password is never stored as plaintext. If you forget it, records cannot be recovered.'}</p>
        <label class="vf-field">
          <span>{t('masterPassword')}</span>
          <input type="password" bind:value={masterPassword} placeholder="12+ karakter" />
        </label>
        <label class="vf-field">
          <span>{t('confirmPassword')}</span>
          <input type="password" bind:value={confirmPassword} on:keydown={handleSetupKeydown} />
        </label>
        <div class="vf-inline-controls">
          <select bind:value={language} aria-label={t('language')}><option value="tr">Türkçe</option><option value="en">English</option></select>
          <select bind:value={theme} aria-label={t('theme')}><option value="dark">{t('dark')}</option><option value="light">{t('light')}</option></select>
        </div>
        <button class="vf-primary vf-shine" type="submit">{t('createVault')}</button>
        {#if error}<p class="vf-error">{error}</p>{/if}
        {#if notice}<p class="vf-notice">{notice}</p>{/if}
      </form>
    </section>
  </main>
{:else if !status.unlocked}
  <main class="vf-gate vf-aurora">
    <div class="vf-sky" aria-hidden="true"><span></span><span></span><span></span><span></span></div>
    <section class="vf-auth-shell">
      <div class="vf-auth-visual vf-frost">
        <div class="vf-orbit-scene">
          <img src={vaultHero} alt="VaultForge secure vault visual" />
          <i class="vf-node n1"></i><i class="vf-node n2"></i><i class="vf-node n3"></i>
        </div>
        <p class="vf-kicker">Zero plaintext vault</p>
        <h1>{t('heroTitle')}</h1>
        <p>{t('heroText')}</p>
        <div class="vf-auth-chips">
          <span>Clipboard wipe</span><span>Local database</span><span>Audit log</span>
        </div>
      </div>
      <form class="vf-auth-card vf-frost" on:submit|preventDefault={unlockVault}>
        <div class="vf-auth-logo">VF</div>
        <p class="vf-kicker">VaultForge</p>
        <h2>{t('unlockTitle')}</h2>
        <p class="vf-muted">{language === 'tr' ? 'Anahtarlama materyali yalnızca oturum açıkken bellekte tutulur.' : 'Key material stays in memory only while the session is unlocked.'}</p>
        <label class="vf-field">
          <span>{t('masterPassword')}</span>
          <input type="password" bind:value={masterPassword} on:keydown={handleUnlockKeydown} />
        </label>
        <div class="vf-inline-controls">
          <select bind:value={language} aria-label={t('language')}><option value="tr">Türkçe</option><option value="en">English</option></select>
          <select bind:value={theme} aria-label={t('theme')}><option value="dark">{t('dark')}</option><option value="light">{t('light')}</option></select>
        </div>
        <button class="vf-primary vf-shine" type="submit">{t('unlock')}</button>
        {#if error}<p class="vf-error">{error}</p>{/if}
        {#if notice}<p class="vf-notice">{notice}</p>{/if}
      </form>
    </section>
  </main>
{:else}
  <main class:privacy-mode={privacyMode} class="vf-app vf-aurora">
    <div class="vf-sky" aria-hidden="true"><span></span><span></span><span></span><span></span></div>
    <div class="vf-mesh" aria-hidden="true"></div>

    <header class="vf-topbar vf-frost">
      <button class="vf-brandmark" on:click={() => (activeView = 'vault')} aria-label="VaultForge home">
        <span>VF</span>
      </button>
      <div class="vf-titleblock">
        <p class="vf-kicker">Local encrypted vault</p>
        <h1>VaultForge</h1>
      </div>
      <nav class="vf-view-switch" aria-label="Main navigation">
        <button class:active={activeView === 'vault'} on:click={() => (activeView = 'vault')}>{t('vault')}</button>
        <button class:active={activeView === 'security'} on:click={() => (activeView = 'security')}>{t('security')}</button>
        <button class:active={activeView === 'settings'} on:click={() => (activeView = 'settings')}>{t('settings')}</button>
      </nav>
      <div class="vf-command-search">
        <span>⌕</span>
        <input bind:value={searchQuery} placeholder={t('search')} />
      </div>
      <button class="vf-icon-button" class:active={privacyMode} on:click={() => (privacyMode = !privacyMode)} title={t('privacyMode')}>◐</button>
      <button class="vf-icon-button" on:click={() => (menuOpen = !menuOpen)} aria-label={t('featureMenu')}><span class="vf-hamb"><i></i><i></i><i></i></span></button>
    </header>

    {#if menuOpen}
      <aside class="vf-feature-popover vf-frost">
        <div class="vf-popover-head">
          <div><p class="vf-kicker">VaultForge</p><h3>{t('featureMenu')}</h3></div>
          <button class="vf-ghost vf-round" on:click={() => (menuOpen = false)}>×</button>
        </div>
        <button on:click={() => { activeView = 'vault'; selected = null; menuOpen = false; }}>{language === 'tr' ? 'Yeni kayıt akışını aç' : 'Open new item flow'}</button>
        <button on:click={() => { activeView = 'security'; menuOpen = false; }}>{language === 'tr' ? 'Güvenlik merkezine git' : 'Go to security center'}</button>
        <button on:click={() => { privacyMode = !privacyMode; menuOpen = false; }}>{privacyMode ? (language === 'tr' ? 'Gizlilik modunu kapat' : 'Disable privacy mode') : t('privacyMode')}</button>
        <button on:click={() => { setRotationPreset(90); activeView = 'vault'; menuOpen = false; }}>{language === 'tr' ? '90 gün rotasyon planla' : 'Plan 90-day rotation'}</button>
        <button on:click={() => { void compactDatabase(); menuOpen = false; }}>{t('compactDb')}</button>
        <div class="vf-popover-controls">
          <select bind:value={theme}><option value="dark">{t('dark')}</option><option value="light">{t('light')}</option></select>
          <select bind:value={language}><option value="tr">TR</option><option value="en">EN</option></select>
        </div>
      </aside>
    {/if}

    {#if error || notice || copiedUntil}
      <section class="vf-toast-stack">
        {#if error}<div class="vf-toast error">{error}</div>{/if}
        {#if notice}<div class="vf-toast notice">{notice}</div>{/if}
        {#if copiedUntil}<div class="vf-toast">Clipboard → {copiedUntil}</div>{/if}
      </section>
    {/if}

    <section class="vf-hero-row">
      <article class="vf-hero-panel vf-frost">
        <div>
          <p class="vf-kicker">{language === 'tr' ? 'Şifreli kara kutu sistemi' : 'Encrypted black-box system'}</p>
          <h2>{language === 'tr' ? 'Sade, hızlı ve odaklı güvenli kasa.' : 'A calm, fast and focused secure vault.'}</h2>
          <p class="vf-muted">{language === 'tr' ? 'Tüm kayıt akışı tek yerde: ara, filtrele, önerilen parola üret, kaydet ve güvenlik skorunu izle.' : 'One clean workflow: search, filter, generate suggested passwords, save and monitor the security score.'}</p>
        </div>
        <div class="vf-score-orb" style={scoreRingStyle(visibleScore)}>
          <strong>{visibleScore}</strong>
          <span>{t('securityScore')}</span>
        </div>
      </article>
      <article class="vf-stat-strip vf-frost">
        <div><strong>{itemStats.total}</strong><span>{language === 'tr' ? 'Toplam' : 'Total'}</span></div>
        <div><strong>{itemStats.strong}</strong><span>{language === 'tr' ? 'Güçlü' : 'Strong'}</span></div>
        <div><strong>{itemStats.weak}</strong><span>{t('weak')}</span></div>
        <div><strong>{itemStats.boxes}</strong><span>{language === 'tr' ? 'Kara kutu' : 'Boxes'}</span></div>
      </article>
    </section>

    {#if activeView === 'vault'}
      <section class="vf-workspace">
        <aside class="vf-vault-rail vf-frost">
          <div class="vf-filter-cloud">
            <button class:active={filterMode === 'all'} on:click={() => (filterMode = 'all')}>{t('all')}</button>
            <button class:active={filterMode === 'favorites'} on:click={() => (filterMode = 'favorites')}>★ {t('favorites')}</button>
            <button class:active={filterMode === 'weak'} on:click={() => (filterMode = 'weak')}>⚠ {t('weak')}</button>
            <button class:active={filterMode === 'expired'} on:click={() => (filterMode = 'expired')}>↻ {t('expired')}</button>
          </div>
          <div class="vf-box-carousel">
            <button class:active={activeBoxFilter === 'all'} on:click={() => (activeBoxFilter = 'all')}>
              <span>▣</span><strong>{t('allBoxes')}</strong><small>{items.length}</small>
            </button>
            {#each vaultBoxStats as box}
              <button class:active={activeBoxFilter === box.name} on:click={() => (activeBoxFilter = box.name)}>
                <span>⬢</span><strong>{boxLabel(box.name)}</strong><small>{box.count} kayıt · {box.weak} zayıf</small>
              </button>
            {/each}
          </div>
          <div class="vf-item-stream">
            {#each filteredItems as item (item.id)}
              <button class="vf-item-card" class:active={selected?.id === item.id} on:click={() => selectItem(item)}>
                <span class="vf-type-icon">{itemTypes[item.itemType]?.icon ?? '✦'}</span>
                <div>
                  <strong>{item.title}</strong>
                  <small>{typeLabel(item.itemType)} · {boxLabel(extractBoxName(item.tags))}</small>
                  <em>{item.username || item.url || displayTags(item.tags)}</em>
                </div>
                <b class={scoreClass(item.strengthScore)}>{item.strengthScore}</b>
              </button>
            {/each}
            {#if filteredItems.length === 0}
              <div class="vf-empty-state"><span>＋</span><p>{t('empty')}</p></div>
            {/if}
          </div>
        </aside>

        <section class="vf-detail-stage vf-frost">
          {#if selected}
            <div class="vf-detail-head">
              <div>
                <p class="vf-kicker">{typeLabel(selected.itemType)} · {boxLabel(extractBoxName(selected.tags))}</p>
                <h2>{selected.title}</h2>
                <p class="vf-muted">{selected.url || selected.username || displayTags(selected.tags)}</p>
              </div>
              <div class="vf-detail-actions">
                <button class="vf-ghost vf-round" on:click={() => toggleFavorite(selected!)}>{selected.favorite ? '★' : '☆'}</button>
                <button class="vf-ghost" on:click={() => startEdit(selected!)}>{t('edit')}</button>
              </div>
            </div>
            <div class="vf-secret-card">
              <p class="vf-kicker">{t('secret')}</p>
              <div class="vf-secret-line">
                <code>{revealed[selected.id] ?? '••••••••••••••••••••••••'}</code>
                <div>
                  {#if revealed[selected.id]}
                    <button class="vf-ghost" on:click={() => hideSecret(selected!.id)}>{t('hide')}</button>
                    <button class="vf-primary small" on:click={() => copyText(revealed[selected!.id])}>{t('copy')}</button>
                  {:else}
                    <button class="vf-primary small" on:click={() => revealSecret(selected!)}>{t('reveal')}</button>
                  {/if}
                </div>
              </div>
            </div>
            <div class="vf-detail-grid">
              <div><span>{t('username')}</span><strong>{selected.username || '-'}</strong>{#if selected.username}<button class="vf-link" on:click={() => copyText(selected!.username ?? '', t('copyUsername'))}>{t('copy')}</button>{/if}</div>
              <div><span>{t('url')}</span><strong>{selected.url || '-'}</strong>{#if selected.url}<button class="vf-link" on:click={() => window.open(selected!.url ?? '', '_blank')}>{t('open')}</button>{/if}</div>
              <div><span>{t('expiresAt')}</span><strong>{formatDate(selected.expiresAt)}</strong></div>
              <div><span>{t('tags')}</span><strong>{displayTags(selected.tags)}</strong></div>
            </div>
            <div class="vf-note-box"><span>{t('notes')}</span><p>{selected.notes || '-'}</p></div>
            <div class="vf-danger-row">
              <button class="vf-danger" on:click={() => removeItem(selected!)}>{t('delete')}</button>
            </div>
          {:else}
            <div class="vf-stage-empty">
              <div class="vf-empty-orb">＋</div>
              <h2>{t('selectedItem')}</h2>
              <p>{t('chooseItem')}</p>
            </div>
          {/if}
        </section>

        <aside class="vf-compose-panel vf-frost">
          <div class="vf-compose-head">
            <div><p class="vf-kicker">{editingId ? t('editItem') : t('newItem')}</p><h2>{editingId ? t('update') : t('save')}</h2></div>
            {#if editingId}<button class="vf-ghost vf-round" on:click={cancelEdit}>×</button>{/if}
          </div>
          <div class="vf-template-row">
            <button class:active={selectedTemplate === 'login'} on:click={() => quickTemplate('login')}>Login</button>
            <button class:active={selectedTemplate === 'api_key'} on:click={() => quickTemplate('api_key')}>API</button>
            <button class:active={selectedTemplate === 'secure_note'} on:click={() => quickTemplate('secure_note')}>Note</button>
            <button class:active={selectedTemplate === 'server'} on:click={() => quickTemplate('server')}>Server</button>
          </div>
          <label class="vf-field"><span>{t('title')}</span><input id="title-input" bind:value={draft.title} placeholder="GitHub, okul hesabı, API..." /></label>
          <div class="vf-two">
            <label class="vf-field"><span>{t('type')}</span><select bind:value={draft.itemType}>{#each Object.entries(itemTypes) as [key, item]}<option value={key}>{item[language]}</option>{/each}</select></label>
            <label class="vf-field"><span>{t('blackBox')}</span><input bind:value={blackBoxInput} placeholder="Main Black Box" /></label>
          </div>
          <div class="vf-two">
            <label class="vf-field"><span>{t('username')}</span><input bind:value={draft.username} /></label>
            <label class="vf-field"><span>{t('url')}</span><input bind:value={draft.url} placeholder="https://" /></label>
          </div>
          <label class="vf-field vf-secret-input-wrap">
            <span>{t('secret')}</span>
            {#if suggestionVisible && recommendedPassword}
              <button class="vf-suggestion-card" type="button" on:click={applySuggestedPassword} aria-label={t('useSuggestion')}>
                <strong>{recommendedPassword}</strong>
              </button>
            {/if}
            <div class="vf-input-action">
              <input id="secret-input" class:typing={isSecretTyping} type={secretInputVisible ? 'text' : 'password'} bind:value={draft.secret} on:focus={preparePasswordSuggestion} on:input={analyzeCurrentSecret} />
              <button type="button" on:click={() => (secretInputVisible = !secretInputVisible)}>{secretInputVisible ? t('hide') : t('reveal')}</button>
              <button type="button" on:click={fillGeneratedPassword}>{t('generate')}</button>
            </div>
          </label>
          {#if analysis}
            <div class="vf-analysis-card">
              <div class="vf-mini-ring" style={scoreRingStyle(analysis.score)}>{analysis.score}</div>
              <div><strong class={scoreClass(analysis.score)}>{analysis.label}</strong><p>{analysis.suggestions.join(' ') || scoreLabel(analysis.score)}</p></div>
            </div>
          {/if}
          <div class="vf-rotation-row">
            <span>{t('rotationPlanner')}</span>
            <button on:click={() => setRotationPreset(30)}>30g</button>
            <button on:click={() => setRotationPreset(90)}>90g</button>
            <button on:click={() => setRotationPreset(180)}>180g</button>
          </div>
          <div class="vf-two">
            <label class="vf-field"><span>{t('expiresAt')}</span><input type="date" bind:value={draft.expiresAt} /></label>
            <label class="vf-check"><input type="checkbox" bind:checked={draft.favorite} /> <span>{t('favorite')}</span></label>
          </div>
          <label class="vf-field"><span>{t('notes')}</span><textarea bind:value={draft.notes} rows="3"></textarea></label>
          <label class="vf-field"><span>{t('tags')}</span><input bind:value={tagInput} placeholder="iş, okul, api" /></label>
          <details class="vf-generator-drawer">
            <summary>{t('generator')}</summary>
            <label class="vf-range"><span>{t('length')} · {generator.length}</span><input type="range" min="8" max="128" bind:value={generator.length} /></label>
            <div class="vf-check-grid">
              <label><input type="checkbox" bind:checked={generator.lowercase} /> {t('lowercase')}</label>
              <label><input type="checkbox" bind:checked={generator.uppercase} /> {t('uppercase')}</label>
              <label><input type="checkbox" bind:checked={generator.numbers} /> {t('numbers')}</label>
              <label><input type="checkbox" bind:checked={generator.symbols} /> {t('symbols')}</label>
            </div>
          </details>
          <button class="vf-primary vf-shine vf-full" on:click={saveItem}>{editingId ? t('update') : t('save')}</button>
        </aside>
      </section>
    {:else if activeView === 'security'}
      <section class="vf-security-board">
        <article class="vf-security-hero vf-frost">
          <div class="vf-score-orb xl" style={scoreRingStyle(securityReport?.securityScore ?? 100)}><strong>{securityReport?.securityScore ?? 100}</strong><span>{t('securityScore')}</span></div>
          <div><p class="vf-kicker">{t('securityCenter')}</p><h2>{language === 'tr' ? 'Kasanın güvenlik kokpiti' : 'Vault security cockpit'}</h2><p class="vf-muted">{t('securityNote')}</p></div>
        </article>
        <div class="vf-security-metrics">
          <div class="vf-frost"><strong>{securityReport?.averageScore ?? 100}</strong><span>{t('averageScore')}</span></div>
          <div class="vf-frost"><strong>{securityReport?.weakCount ?? 0}</strong><span>{t('weak')}</span></div>
          <div class="vf-frost"><strong>{securityReport?.reusedCount ?? 0}</strong><span>{t('reused')}</span></div>
          <div class="vf-frost"><strong>{securityReport?.expiredCount ?? 0}</strong><span>{t('expired')}</span></div>
        </div>
        <div class="vf-security-columns">
          <section class="vf-frost"><h3>{t('blackBox')}</h3>{#each vaultBoxStats as box}<div class="vf-row-card"><strong>{boxLabel(box.name)}</strong><span>{box.count} kayıt · {box.weak} zayıf</span></div>{/each}{#if vaultBoxStats.length === 0}<p class="vf-muted">-</p>{/if}</section>
          <section class="vf-frost"><h3>{language === 'tr' ? 'Öneriler' : 'Recommendations'}</h3>{#each securityReport?.recommendations ?? [] as r}<div class="vf-reco"><span>✦</span><p>{r}</p></div>{/each}</section>
          <section class="vf-frost"><h3>{t('changeMaster')}</h3><label class="vf-field"><span>{t('currentPassword')}</span><input type="password" bind:value={changeCurrentPassword} /></label><label class="vf-field"><span>{t('newPassword')}</span><input type="password" bind:value={changeNewPassword} /></label><label class="vf-field"><span>{t('repeatNewPassword')}</span><input type="password" bind:value={changeConfirmPassword} /></label><button class="vf-primary" on:click={changeMasterPassword}>{t('change')}</button></section>
          <section class="vf-frost"><h3>{t('backup')}</h3><div class="vf-actions"><button class="vf-ghost" on:click={exportBackup}>{t('exportBackup')}</button><button class="vf-ghost" disabled={!backupJson} on:click={copyBackup}>{t('copyBackup')}</button></div><textarea class="vf-backup" readonly rows="7" bind:value={backupJson} placeholder="Encrypted JSON backup"></textarea></section>
          <section class="vf-frost wide"><h3>{t('audit')}</h3><div class="vf-audit-timeline">{#each auditEvents as event}<div><i></i><strong>{event.action}</strong><span>{formatDate(event.createdAt)} · {event.detail || '-'}</span></div>{/each}{#if auditEvents.length === 0}<p class="vf-muted">-</p>{/if}</div></section>
        </div>
      </section>
    {:else}
      <section class="vf-settings-board">
        <section class="vf-frost"><h3>{t('settings')}</h3><label class="vf-field"><span>{t('theme')}</span><select bind:value={theme}><option value="dark">{t('dark')}</option><option value="light">{t('light')}</option></select></label><label class="vf-field"><span>{t('language')}</span><select bind:value={language}><option value="tr">Türkçe</option><option value="en">English</option></select></label><label class="vf-field"><span>{t('autoLock')}</span><select bind:value={autoLockMinutes}><option value={1}>1 dk</option><option value={5}>5 dk</option><option value={15}>15 dk</option><option value={30}>30 dk</option><option value={60}>60 dk</option></select></label><button class="vf-primary" on:click={compactDatabase}>{t('compactDb')}</button></section>
        <section class="vf-frost"><h3>{t('shortcutTitle')}</h3><div class="vf-shortcuts"><div><kbd>Ctrl</kbd><kbd>L</kbd><span>{t('lock')}</span></div><div><kbd>Ctrl</kbd><kbd>N</kbd><span>{t('newItem')}</span></div><div><kbd>Ctrl</kbd><kbd>K</kbd><span>{t('featureMenu')}</span></div><div><kbd>20s</kbd><span>Clipboard</span></div><div><kbd>30s</kbd><span>Reveal timeout</span></div></div></section>
        <section class="vf-frost wide"><h3>{t('dbPath')}</h3><code class="vf-path">{status.dbPath}</code></section>
        <section class="vf-frost"><h3>{t('autoLock')}</h3><div class="vf-lock-control"><select bind:value={autoLockMinutes}><option value={1}>1 dk</option><option value={5}>5 dk</option><option value={15}>15 dk</option><option value={30}>30 dk</option><option value={60}>60 dk</option></select><button class="vf-danger" on:click={lockVault}>{t('lock')}</button></div></section>
      </section>
    {/if}
  </main>
{/if}

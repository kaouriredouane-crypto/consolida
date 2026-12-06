/** Texts of the viewer (CLAUDE.md C9): French by default, English. */
const fr = {
  readOnly: 'Lecture seule',
  expiresOn: 'Lecture seule · expire le {date}',
  codeTitle: 'Saisissez le code de partage',
  codeHelp: 'Ce document est chiffré. Son auteur vous a transmis le code séparément (12 caractères).',
  codeLabel: 'Code de partage',
  open: 'Ouvrir',
  opening: 'Déchiffrement…',
  wrongCode: 'Code incorrect. Vérifiez les 12 caractères.',
  expiredTitle: 'Lien expiré',
  expiredBody: 'Ce partage a expiré le {date}. Demandez un nouveau partage à son auteur.',
  malformedTitle: 'Partage illisible',
  malformedBody: 'Ce fichier de partage est incomplet ou a été modifié.',
  emptyTitle: 'Aucun partage à afficher',
  emptyBody: 'Ce visualiseur s’ouvre à partir d’un fichier de partage produit par Consolida.',
  unsupported:
    'Ce navigateur est trop ancien pour ouvrir ce partage. Utilisez une version récente de Chrome, Edge, Firefox ou Safari.',
  sharedBy: 'Partagé par {author} le {date}',
  pages: 'Pages du partage',
  detail: 'Détail de la ligne',
  close: 'Fermer',
  theme: 'Changer de thème',
  more: 'Toucher une ligne pour voir toutes les colonnes',
  chartHint: 'Touchez une barre ou un point pour lire sa valeur.',
  pinTitle: 'Saisissez le code PIN',
  pinHelp: 'Ce partage est protégé. Son auteur vous a donné le code PIN (6 chiffres).',
  pinLabel: 'Code PIN',
  wrongPin: 'PIN incorrect. Essais restants : {n}.',
  blockedTitle: 'Partage bloqué',
  blockedBody: 'Trop de codes PIN incorrects ont été saisis. Demandez à l’auteur du partage de le débloquer.',
  closedBody: 'Ce partage a expiré ou a été révoqué par son auteur.',
  offline:
    'Le serveur de partage ne répond pas. Vérifiez que vous êtes sur le même réseau Wi-Fi que l’ordinateur de l’auteur.',
  linkTitle: 'Lien incomplet',
  linkBody: 'Ce lien est incomplet. Ouvrez-le à nouveau depuis le message reçu, ou scannez le QR code.',
};

type Key = keyof typeof fr;

const en: Record<Key, string> = {
  readOnly: 'Read only',
  expiresOn: 'Read only · expires on {date}',
  codeTitle: 'Enter the share code',
  codeHelp: 'This document is encrypted. Its author sent you the code separately (12 characters).',
  codeLabel: 'Share code',
  open: 'Open',
  opening: 'Decrypting…',
  wrongCode: 'Wrong code. Check the 12 characters.',
  expiredTitle: 'Link expired',
  expiredBody: 'This share expired on {date}. Ask its author for a new share.',
  malformedTitle: 'Unreadable share',
  malformedBody: 'This share file is incomplete or has been altered.',
  emptyTitle: 'No share to display',
  emptyBody: 'This viewer opens from a share file produced by Consolida.',
  unsupported:
    'This browser is too old to open this share. Use a recent version of Chrome, Edge, Firefox or Safari.',
  sharedBy: 'Shared by {author} on {date}',
  pages: 'Shared pages',
  detail: 'Row detail',
  close: 'Close',
  theme: 'Switch theme',
  more: 'Tap a row to see every column',
  chartHint: 'Tap a bar or a point to read its value.',
  pinTitle: 'Enter the PIN',
  pinHelp: 'This share is protected. Its author gave you the PIN (6 digits).',
  pinLabel: 'PIN',
  wrongPin: 'Wrong PIN. Attempts left: {n}.',
  blockedTitle: 'Share blocked',
  blockedBody: 'Too many wrong PINs were typed. Ask the author of the share to unblock it.',
  closedBody: 'This share has expired or was revoked by its author.',
  offline:
    'The share server does not answer. Check that you are on the same Wi-Fi network as the author’s computer.',
  linkTitle: 'Incomplete link',
  linkBody: 'This link is incomplete. Open it again from the message you received, or scan the QR code.',
};

let lang: 'fr' | 'en' = navigator.language.toLowerCase().startsWith('en') ? 'en' : 'fr';

export function setLang(l: 'fr' | 'en'): void {
  lang = l;
  document.documentElement.lang = l;
}

export function currentLang(): 'fr' | 'en' {
  return lang;
}

export function t(key: Key, values: Record<string, string> = {}): string {
  const text = (lang === 'en' ? en : fr)[key];
  return text.replace(/\{(\w+)\}/g, (_, k: string) => values[k] ?? '');
}

/** Date and time in the reader's language. */
export function formatDate(ms: number): string {
  return new Intl.DateTimeFormat(lang === 'en' ? 'en-GB' : 'fr-FR', {
    dateStyle: 'long',
    timeStyle: 'short',
  }).format(new Date(ms));
}

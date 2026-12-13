import type { ErrorCode } from '$lib/bindings/ErrorCode';
import { t } from '$lib/i18n';

/**
 * One translated message per error code. The `Record<ErrorCode, …>` type makes
 * `npm run check` fail as soon as Rust adds a code without a message here.
 * Values are functions so the text follows the active language.
 */
export const ERROR_MESSAGES: Record<ErrorCode, () => string> = {
  internal: () => t('Une erreur inattendue est survenue.'),
  invalidArgument: () => t('La valeur saisie n’est pas valide.'),
  configWrite: () => t('Impossible d’enregistrer la configuration.'),
  configTooNew: () =>
    t(
      'La configuration vient d’une version plus récente de Deskboard : elle est en lecture seule.',
    ),
  configRecoveredFromBackup: () =>
    t('La configuration était illisible : la version précédente a été restaurée.'),
  windowCreate: () => t('Impossible d’ouvrir la fenêtre.'),
  widgetNotFound: () => t('Ce widget n’existe plus.'),
  urlNotAllowed: () => t('Cette adresse ne peut pas être ouverte par Deskboard.'),
  openFailed: () => t('Windows n’a pas pu ouvrir cet élément.'),
  folderNotFound: () => t('Ce dossier n’existe plus.'),
  programNotFound: () => t('Programme introuvable.'),
  actionInvalid: () => t('Cette action est incomplète : configure-la.'),
  linearKeyMissing: () => t('Aucune clé API Linear : ajoute-la dans les Paramètres.'),
  linearKeyInvalid: () => t('Linear a refusé cette clé API.'),
  linearRateLimited: () => t('Trop de requêtes vers Linear : nouvel essai plus tard.'),
  linearUnreachable: () => t('Linear est injoignable (hors ligne ?).'),
  linearApi: () => t('Linear a renvoyé une erreur.'),
  secretStore: () => t('Le Gestionnaire d’identifiants Windows est inaccessible.'),
  imageInvalid: () => t('Image refusée : PNG, JPEG, GIF ou WebP de 10 Mo au plus.'),
  imageWrite: () => t('L’image n’a pas pu être enregistrée.'),
  ticketTargetInvalid: () =>
    t('Ce module n’envoie ses tâches nulle part : choisis un projet Linear ou un dépôt GitHub.'),
  githubTokenMissing: () => t('Aucun jeton GitHub : ajoute-le dans les Paramètres.'),
  githubTokenInvalid: () => t('GitHub a refusé ce jeton.'),
  githubUnreachable: () => t('GitHub est injoignable (hors ligne ?).'),
  githubApi: () => t('GitHub a renvoyé une erreur.'),
  configReset: () =>
    t(
      'La configuration était illisible : Deskboard repart de zéro (l’ancien fichier est conservé).',
    ),
};

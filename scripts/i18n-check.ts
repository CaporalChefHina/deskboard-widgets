import { formatReport, isClean } from './i18n/extract.ts';
import { checkProject } from './i18n/project.ts';

const report = checkProject();
if (isClean(report)) {
  console.log('i18n: every key has an English translation.');
} else {
  console.error(formatReport(report));
  console.error('\nFix locales/en.json (see .claude/skills/deskboard-i18n).');
  process.exit(1);
}

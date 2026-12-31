export const appName = 'Rustmail';
export const siteName = 'Rustmail Docs';
export const siteUrl = 'https://rustmail-docs.akinat0r.dev';
export const websiteUrl = 'https://rustmail.akinat0r.dev';
export const repositoryUrl = 'https://github.com/Rustmail/rustmail';

export function editUrl(pagePath: string) {
  return `${repositoryUrl}/edit/main/docs/content/docs/${encodeURI(pagePath)}`;
}

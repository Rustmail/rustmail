export const appName = 'Rustmail';
export const repositoryUrl = 'https://github.com/Rustmail/rustmail';

export function editUrl(pagePath: string) {
  return `${repositoryUrl}/edit/main/docs/content/docs/${encodeURI(pagePath)}`;
}

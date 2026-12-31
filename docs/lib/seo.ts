import type { Metadata } from 'next';
import { siteName, siteUrl, websiteUrl } from './shared';

interface PageInfo {
  title: string;
  description?: string;
  url: string;
}

const homeTitle = `${siteName} | Self-hosted Discord modmail bot`;
const socialImage = {
  url: '/static/social.png',
  width: 1200,
  height: 630,
  alt: 'Rustmail documentation',
};

const isHome = (page: PageInfo) => page.url === '/';

export function pageMetadata(page: PageInfo): Metadata {
  const { title, description, url } = page;
  const socialTitle = isHome(page) ? homeTitle : title;

  return {
    title: isHome(page) ? { absolute: homeTitle } : title,
    description,
    alternates: { canonical: url },
    openGraph: {
      type: isHome(page) ? 'website' : 'article',
      siteName,
      locale: 'en_US',
      title: socialTitle,
      description,
      url,
      images: [socialImage],
    },
    twitter: {
      card: 'summary_large_image',
      title: socialTitle,
      description,
      images: [socialImage],
    },
  };
}

function homeGraph({ description }: PageInfo) {
  return [
    {
      '@type': 'WebSite',
      name: siteName,
      url: `${siteUrl}/`,
      description,
      inLanguage: 'en',
      about: { '@id': `${websiteUrl}/#software` },
      publisher: { '@id': `${websiteUrl}/#organization` },
    },
  ];
}

function articleGraph({ title, description, url }: PageInfo) {
  const pageUrl = `${siteUrl}${url}`;
  return [
    {
      '@type': 'TechArticle',
      headline: title,
      description,
      url: pageUrl,
      inLanguage: 'en',
      about: { '@id': `${websiteUrl}/#software` },
      publisher: { '@id': `${websiteUrl}/#organization` },
    },
    {
      '@type': 'BreadcrumbList',
      itemListElement: [
        { '@type': 'ListItem', position: 1, name: siteName, item: `${siteUrl}/` },
        { '@type': 'ListItem', position: 2, name: title, item: pageUrl },
      ],
    },
  ];
}

export function pageJsonLd(page: PageInfo) {
  const graph = isHome(page) ? homeGraph(page) : articleGraph(page);
  return JSON.stringify({ '@context': 'https://schema.org', '@graph': graph }).replace(
    /</g,
    '\\u003c',
  );
}

/** Facts about where the page runs, fixed for the page's lifetime. */

/** Any periods.io page is production; anything else is a development build using local servers. */
const production = location.origin.includes('periods.io');

export const apiOrigin = production ? 'https://api.periods.io' : 'http://localhost:8081';
export const accountOrigin = production ? 'https://account.periods.io' : 'http://localhost:8082';
export const homeOrigin = production ? 'https://periods.io' : location.origin;

/** The compact page that the Chrome extension shows in its popup. */
export const isExtension = location.pathname === '/extn';

/** Search engines see the page's title rather than the countdown. */
export const isCrawler = /bot|googlebot|crawler|spider|robot|crawling/i.test(navigator.userAgent);

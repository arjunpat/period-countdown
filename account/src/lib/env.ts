/** Where the page runs, fixed for the page's lifetime. */

/** Any periods.io page is production; anything else is a development build using local servers. */
export const production = location.origin.includes('periods.io');

export const apiOrigin = production ? 'https://api.periods.io' : 'http://localhost:8081';
export const accountOrigin = production ? 'https://account.periods.io' : 'http://localhost:8082';
/** The countdown site. */
export const homeUrl = production ? 'https://periods.io' : 'http://localhost:8080';

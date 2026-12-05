import base from './playwright.config';
export default { ...base, use: { ...base.use, video: 'off', trace: 'off', screenshot: 'off' } };

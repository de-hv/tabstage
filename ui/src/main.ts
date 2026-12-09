import { start } from './terminal/session';

const root = document.getElementById('root');
if (!root) throw new Error('missing #root element in index.html');

void start(root);

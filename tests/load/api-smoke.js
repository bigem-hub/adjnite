import http from 'k6/http';
import { check, sleep } from 'k6';

// adjnite k6 smoke/load skeleton.
// Targets: non-AI endpoints p95 < 300ms. First AI token < 2s (separate test).

export const options = {
  vus: 5,
  duration: '30s',
  thresholds: {
    http_req_failed: ['rate<0.01'],
    http_req_duration: ['p(95)<300'],
  },
};

const BASE_URL = __ENV.ADJNITE_API_BASE_URL || 'http://localhost:4000';

export default function () {
  const res = http.get(`${BASE_URL}/health`);
  check(res, {
    'status is 200': (r) => r.status === 200,
  });
  sleep(1);
}

import Application from './build/index.js';

export default {
  async fetch(request, env, context) {
    let waits = 0;
    const invocation = {
      waitUntil(promise) { waits++; context.waitUntil(promise); },
      passThroughOnException() { context.passThroughOnException(); },
      props: context.props,
    };
    const response = await new Application(invocation, env).fetch(request);
    const headers = new Headers(response.headers);
    headers.set('x-test-wait-until-count', String(waits));
    return new Response(response.body, { status: response.status, headers });
  },
};

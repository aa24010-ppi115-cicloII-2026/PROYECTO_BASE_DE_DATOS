export class ApiError extends Error {
  constructor(public status: number, public code: string, message: string) { super(message); }
}
export class Api {
  token: string | null = null;
  onExpired = () => {};
  async request<T>(path: string, method = 'GET', body?: unknown, options: { expireSessionOn401?: boolean } = {}): Promise<T> {
    let response: Response;
    try {
      response = await fetch(path, {
        method, cache: 'no-store', signal: AbortSignal.timeout(25000),
        headers: { ...(body === undefined ? {} : { 'Content-Type': 'application/json' }), ...(this.token ? { Authorization: `Bearer ${this.token}` } : {}) },
        body: body === undefined ? undefined : JSON.stringify(body),
      });
    } catch {
      throw new ApiError(0, 'conexion', 'No se pudo confirmar la respuesta. Revisa la conexión con la API.');
    }
    if (response.status === 401 && this.token && options.expireSessionOn401 !== false) { this.token = null; this.onExpired(); }
    let data;
    try { data = response.status === 204 ? null : await response.json(); }
    catch { throw new ApiError(0, 'respuesta_incierta', 'La respuesta no pudo interpretarse. Comprueba la operación antes de repetirla.'); }
    if (!response.ok) throw new ApiError(response.status, data?.error?.codigo || 'error', data?.error?.mensaje || 'No se pudo completar la solicitud.');
    return data as T;
  }
}

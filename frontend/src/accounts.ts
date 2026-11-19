import { Api, ApiError } from './api.js';
import { escape as e } from './domain.js';
import type { User, Role } from './domain.js';
import { accountName, personalPassword } from './accounts-policy.js';

type Options = {
  user(): User | null;
  notice(message: string, error?: boolean): void;
  endSession(message: string, error?: boolean): void;
  dialog(title: string, content: string): void;
};
const roles: Record<Role, string> = { administrador: 'Administrador', vendedor: 'Vendedor', lectura: 'Lectura' };
const field = (form: HTMLFormElement, key: string) => String(new FormData(form).get(key) ?? '');
const pageHeading = (eyebrow: string, title: string, subtitle: string, action = '') => `<div class="page-heading"><div><span class="eyebrow">${eyebrow}</span><h1>${title}<span class="title-dot">.</span></h1><p class="muted">${subtitle}</p></div>${action}</div>`;
const passwordFields = (optional = false) => `<label>${optional ? 'Nueva contraseña (opcional)' : 'Contraseña nueva'}<input name="nueva" type="password" autocomplete="new-password" minlength="12" maxlength="128" ${optional ? '' : 'required'}></label><label>Confirmar contraseña<input name="confirmacion" type="password" autocomplete="new-password" minlength="12" maxlength="128" ${optional ? '' : 'required'}></label>`;

export class Accounts {
  private users: User[] = [];
  private activeOnly = true;
  private requestId = 0;
  private editing: User | null = null;
  constructor(private api: Api, private options: Options) {}

  reset() { this.users = []; this.editing = null; this.activeOnly = true; this.requestId++; }

  renderAccount() {
    const user = this.options.user(); if (!user) return;
    document.querySelector('#page-content')!.innerHTML = pageHeading('TU ACCESO PERSONAL', 'Mi cuenta', 'Consulta tu perfil y elige una contraseña que puedas recordar.') + `<div class="account-grid"><section class="panel account-profile"><span class="account-avatar"><span translate="no">${e(user.usuario.slice(0, 2).toUpperCase())}</span></span><h2><span translate="no">${e(user.usuario)}</span></h2><span class="badge green">${roles[user.rol]}</span><p class="muted">Esta es tu cuenta personal de acceso. Tu rol determina las operaciones disponibles.</p><dl><dt>Estado</dt><dd>${user.activo ? 'Activa' : 'Inactiva'}</dd><dt>Usuario</dt><dd><span translate="no">${e(user.usuario)}</span></dd></dl></section><section class="panel account-password"><div class="panel-title"><div><h3>Cambiar mi contraseña</h3><p>Elige una frase de al menos 12 caracteres que solo tú conozcas.</p></div></div><form id="account-password-form" class="account-form"><label>Contraseña actual<input name="actual" type="password" autocomplete="current-password" required maxlength="128"></label>${passwordFields()}<p class="muted account-hint">Al guardar se cerrarán tus sesiones. Después podrás entrar con la nueva contraseña.</p><p class="form-error" role="alert" hidden></p><button class="button primary" type="submit">Guardar contraseña</button></form></section></div>`;
  }

  renderUsers() {
    const content = document.querySelector('#page-content')!;
    if (this.options.user()?.rol !== 'administrador') { content.innerHTML = '<p role="alert">Tu cuenta no tiene permiso para administrar usuarios.</p>'; return; }
    content.innerHTML = pageHeading('ADMINISTRACIÓN DE ACCESOS', 'Usuarios', 'Crea cuentas personales y asigna a cada persona los permisos que necesita.', '<button class="button primary" data-action="new-user">Crear usuario</button>') + `<section class="panel"><div class="panel-toolbar"><div><h3>Personas con acceso</h3><p class="muted account-hint">Solo los administradores pueden gestionar estas cuentas.</p></div><div class="users-tools"><label class="filter-label">Mostrar<select id="users-filter"><option value="true" ${this.activeOnly ? 'selected' : ''}>Activos</option><option value="false" ${this.activeOnly ? '' : 'selected'}>Inactivos</option></select></label><button class="button small" data-action="refresh-users">Actualizar</button></div></div><div id="users-results" role="region" aria-label="Lista de usuarios"><div class="empty" role="status">Consultando usuarios…</div></div></section><div class="info-strip"><span class="info-icon">i</span><div><strong>Una cuenta para cada persona.</strong><p>Administrador gestiona el sistema; vendedor consulta, vende y cotiza; lectura solo consulta.</p></div></div>`;
    void this.loadUsers().catch(error => this.options.notice(error instanceof Error ? error.message : 'No se pudo cargar la lista.', true));
  }

  async loadUsers() {
    const target = document.querySelector('#users-results'); if (!target) return;
    const requestId = ++this.requestId;
    try {
      const users = await this.api.request<User[]>('/api/usuarios');
      if (!target.isConnected || requestId !== this.requestId) return;
      this.users = users; this.drawUsers();
    } catch (error) {
      if (target.isConnected && requestId === this.requestId) target.innerHTML = '<div class="empty">No se pudieron consultar los usuarios. Pulsa Actualizar para reintentar.</div>';
      throw error;
    }
  }

  filter(value: string) { this.activeOnly = value === 'true'; this.drawUsers(); }

  private drawUsers() {
    const target = document.querySelector('#users-results'); if (!target) return;
    const users = this.users.filter(user => user.activo === this.activeOnly);
    target.innerHTML = users.length ? `<div class="table-scroll"><table><thead><tr><th>Usuario</th><th>Rol</th><th>Estado</th><th><span class="sr-only">Acciones</span></th></tr></thead><tbody>${users.map(user => `<tr><td><strong><span translate="no">${e(user.usuario)}</span></strong>${user.usuario === this.options.user()?.usuario ? '<small class="block muted">Tu cuenta</small>' : ''}</td><td>${roles[user.rol]}</td><td><span class="badge ${user.activo ? 'green' : ''}">${user.activo ? 'Activo' : 'Inactivo'}</span></td><td><button class="text-button" data-action="edit-user" data-user="${e(user.usuario)}">Editar acceso</button></td></tr>`).join('')}</tbody></table></div><div class="pagination"><span>${users.length} ${users.length === 1 ? 'cuenta' : 'cuentas'} ${this.activeOnly ? 'activas' : 'inactivas'}</span></div>` : '<div class="empty">No hay cuentas con este estado.</div>';
  }

  userDialog(username?: string) {
    if (this.options.user()?.rol !== 'administrador') throw new Error('Solo un administrador puede gestionar usuarios.');
    const target = username ? this.users.find(user => user.usuario === username) : null;
    if (username && !target) throw new Error('Actualiza la lista antes de editar esa cuenta.');
    this.editing = target ? { ...target } : null;
    const self = target?.usuario === this.options.user()?.usuario;
    this.options.dialog(target ? 'Editar acceso' : 'Crear usuario', `<form id="user-form" class="dialog-form"><label>Usuario<input name="usuario" autocomplete="off" required minlength="3" maxlength="32" pattern="[A-Za-z0-9_\\-]{3,32}" placeholder="Ej. rodrigo" value="${e(target?.usuario || '')}" ${target ? 'readonly' : ''}></label><label>Rol<select name="rol">${Object.entries(roles).map(([value, name]) => `<option value="${value}" ${(target?.rol || 'vendedor') === value ? 'selected' : ''}>${name}</option>`).join('')}</select></label>${target ? `<label class="checkbox-label"><input name="activo" type="checkbox" ${target.activo ? 'checked' : ''}> Cuenta activa</label>` : ''}${passwordFields(!!target)}<p class="muted">${target ? 'Deja las contraseñas vacías si quieres conservar la actual. Una actualización cierra las sesiones de esa cuenta.' : 'Elige una contraseña de al menos 12 caracteres. El usuario podrá cambiarla desde Mi cuenta.'}</p>${self ? '<p class="muted">Estás editando tu propia cuenta. Al guardar tendrás que iniciar sesión nuevamente.</p>' : ''}<p class="form-error" role="alert" hidden></p><div class="dialog-actions"><button type="button" class="button" data-action="close-dialog">Cancelar</button><button type="submit" class="button primary">${target ? 'Guardar acceso' : 'Crear cuenta'}</button></div></form>`);
  }

  async submit(form: HTMLFormElement) {
    if (form.id === 'account-password-form') { await this.changePassword(form); return; }
    if (this.options.user()?.rol !== 'administrador') throw new Error('Solo un administrador puede gestionar usuarios.');
    const username = this.editing?.usuario || accountName(field(form, 'usuario'));
    const role = field(form, 'rol') as Role;
    if (!Object.hasOwn(roles, role)) throw new Error('Elige un rol válido.');
    const fresh = field(form, 'nueva'), confirmation = field(form, 'confirmacion');
    const password = !this.editing || fresh || confirmation ? personalPassword(fresh, confirmation) : undefined;
    const self = this.editing?.usuario === this.options.user()?.usuario;
    try {
      if (this.editing) {
        await this.api.request('/api/usuarios/' + encodeURIComponent(username), 'PUT', { rol: role, activo: new FormData(form).has('activo'), ...(password === undefined ? {} : { password }) });
      } else {
        await this.api.request('/api/usuarios', 'POST', { usuario: username, password, rol: role });
      }
    } catch (error) {
      if (error instanceof ApiError && (error.status === 0 || error.status >= 500)) {
        if (self) { this.options.endSession('No se pudo confirmar la actualización de tu cuenta. Intenta iniciar sesión con la nueva contraseña, o con la anterior si no la cambiaste.', true); return; }
        throw new Error(`No se pudo confirmar el acceso de ${username}. Actualiza la lista antes de repetir el alta o la edición; si cambiaste su contraseña, comprueba el acceso con la nueva.`);
      }
      throw error;
    } finally { this.clearPasswords(form); }
    form.reset();
    document.querySelector<HTMLDialogElement>('#dialog')?.close();
    if (self) { this.options.endSession('Tu cuenta fue actualizada. Inicia sesión nuevamente.'); return; }
    this.options.notice(this.editing ? 'Acceso actualizado correctamente.' : 'Cuenta creada. Esa persona ya puede iniciar sesión con su usuario y contraseña.');
    this.editing = null; await this.loadUsers();
  }

  private clearPasswords(form: HTMLFormElement) {
    form.querySelectorAll<HTMLInputElement>('input[type="password"]').forEach(input => input.value = '');
  }

  private async changePassword(form: HTMLFormElement) {
    const password = personalPassword(field(form, 'nueva'), field(form, 'confirmacion'));
    try {
      await this.api.request('/api/auth/password', 'POST', { password_actual: field(form, 'actual'), password_nuevo: password }, { expireSessionOn401: false });
    } catch (error) {
      if (error instanceof ApiError && error.status === 401) {
        // Un 401 también puede significar contraseña actual incorrecta, sin revocar la sesión.
        await this.api.request<User>('/api/auth/me');
        throw new Error('La contraseña actual no es correcta. Vuelve a intentarlo.');
      }
      if (error instanceof ApiError && (error.status === 0 || error.status >= 500)) {
        this.options.endSession('No se pudo confirmar el cambio. Intenta entrar con la contraseña nueva; si no funciona, usa la anterior.', true); return;
      }
      throw error;
    } finally { this.clearPasswords(form); }
    form.reset(); this.options.endSession('Contraseña actualizada. Inicia sesión con tu nueva contraseña.');
  }
}

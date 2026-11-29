import { FormEvent, useEffect, useState } from 'react';
import ReactDOM from 'react-dom/client';
import './style.css';

type Product = {
  id: string; sku: string | null; name: string; brand: string | null;
  description: string | null; status: string; version: number;
};
type User = { id: string; email: string; display_name: string };
type Supplier = {
  id: string; name: string; external_reference: string | null;
  notes: string | null; status: string; version: number;
};
type Variant = {
  id: string; product_id: string; variant_code: string; name: string;
  diameter_mm: string | null; thickness_mm: string | null; shape: string | null;
  material: string | null; foam_present: boolean | null;
  pieces_per_pack: string | null; status: string; version: number;
};

async function api<T>(path: string, init?: RequestInit, token?: string | null): Promise<T> {
  const response = await fetch(path, {
    ...init,
    headers: { 'Content-Type': 'application/json', ...(token ? { Authorization: 'Bearer ' + token } : {}), ...init?.headers },
  });
  if (!response.ok) {
    const payload = await response.json().catch(() => null) as { error?: string } | null;
    throw new Error(payload?.error ?? 'Request failed (' + response.status + ')');
  }
  if (response.status === 204) return undefined as T;
  return response.json() as Promise<T>;
}

function formatDecimal(value: string | null): string {
  if (!value) return '—';
  const [whole, fraction = ''] = value.split('.');
  const trimmed = fraction.replace(/0+$/, '');
  return trimmed ? whole + ',' + trimmed : whole;
}

function App() {
  const [token, setToken] = useState<string | null>(null);
  const [user, setUser] = useState<User | null>(null);
  const [products, setProducts] = useState<Product[]>([]);
  const [variants, setVariants] = useState<Variant[]>([]);
  const [suppliers, setSuppliers] = useState<Supplier[]>([]);
  const [showSupplierForm, setShowSupplierForm] = useState(false);
  const [editingSupplierId, setEditingSupplierId] = useState<string | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [showProductForm, setShowProductForm] = useState(false);
  const [showVariantForm, setShowVariantForm] = useState(false);
  const [showProductEdit, setShowProductEdit] = useState(false);
  const [editingVariantId, setEditingVariantId] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  async function loadProducts() {
    if (!token) { setLoading(false); return; }
    setLoading(true);
    setError('');
    try {
      const result = await api<Product[]>('/api/v1/products', undefined, token);
      setProducts(result);
      setSelected((current) => current && result.some((p) => p.id === current) ? current : result[0]?.id ?? null);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Не удалось загрузить каталог');
    } finally {
      setLoading(false);
    }
  }

  async function loadSuppliers() {
    if (!token) return;
    try {
      setSuppliers(await api<Supplier[]>('/api/v1/suppliers', undefined, token));
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Не удалось загрузить поставщиков');
    }
  }

  async function loadVariants(productId: string) {
    if (!token) return;
    try {
      setVariants(await api<Variant[]>('/api/v1/products/' + productId + '/variants', undefined, token));
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Не удалось загрузить варианты');
    }
  }

  useEffect(() => { if (token) { void loadProducts(); void loadSuppliers(); } }, [token]);
  useEffect(() => {
    if (selected && token) void loadVariants(selected);
    else setVariants([]);
  }, [selected, token]);

  async function submitLogin(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const formElement = event.currentTarget;
    const form = new FormData(formElement);
    setSaving(true);
    setError('');
    try {
      const result = await api<{ access_token: string; user: User }>('/api/v1/auth/login', {
        method: 'POST',
        body: JSON.stringify({
          email: String(form.get('email') ?? ''),
          password: String(form.get('password') ?? ''),
        }),
      });
      setToken(result.access_token);
      setUser(result.user);
      formElement.reset();
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Не удалось войти');
    } finally {
      setSaving(false);
    }
  }

  async function logout() {
    if (token) {
      try {
        await fetch('/api/v1/auth/logout', {
          method: 'POST',
          headers: { Authorization: 'Bearer ' + token },
        });
      } catch {
        // Always clear the in-memory token, even if the API is unavailable.
      }
    }
    setToken(null);
    setUser(null);
    setProducts([]);
    setVariants([]);
    setSelected(null);
    setShowProductForm(false);
    setShowVariantForm(false);
    setError('');
  }

  async function submitSupplier(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const formElement = event.currentTarget;
    const form = new FormData(formElement);
    const editing = suppliers.find((item) => item.id === editingSupplierId);
    setSaving(true);
    setError('');
    try {
      const payload = {
        name: String(form.get('name') ?? ''),
        external_reference: String(form.get('external_reference') ?? ''),
        notes: String(form.get('notes') ?? ''),
      };
      if (editing) {
        const updated = await api<Supplier>('/api/v1/suppliers/' + editing.id, {
          method: 'PATCH',
          body: JSON.stringify({ ...payload, expected_version: editing.version }),
        }, token);
        setSuppliers((items) => items.map((item) => item.id === updated.id ? updated : item).sort((a, b) => a.name.localeCompare(b.name)));
      } else {
        const created = await api<Supplier>('/api/v1/suppliers', {
          method: 'POST',
          body: JSON.stringify(payload),
        }, token);
        setSuppliers((items) => [...items, created].sort((a, b) => a.name.localeCompare(b.name)));
      }
      setEditingSupplierId(null);
      setShowSupplierForm(false);
      formElement.reset();
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Не удалось сохранить поставщика');
      if (e instanceof Error && e.message.includes('409')) await loadSuppliers();
    } finally {
      setSaving(false);
    }
  }

  async function archiveSupplier(supplier: Supplier) {
    if (!window.confirm('Архивировать поставщика? История его поставок сохранится.')) return;
    setSaving(true);
    setError('');
    try {
      await api<void>('/api/v1/suppliers/' + supplier.id + '/archive', {
        method: 'POST',
        body: JSON.stringify({ expected_version: supplier.version }),
      }, token);
      setSuppliers((items) => items.filter((item) => item.id !== supplier.id));
      if (editingSupplierId === supplier.id) setEditingSupplierId(null);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Не удалось архивировать поставщика');
      if (e instanceof Error && e.message.includes('409')) await loadSuppliers();
    } finally {
      setSaving(false);
    }
  }

  async function submitProduct(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const formElement = event.currentTarget;
    const form = new FormData(formElement);
    setSaving(true);
    setError('');
    try {
      const created = await api<Product>('/api/v1/products', {
        method: 'POST',
        body: JSON.stringify({
          name: String(form.get('name') ?? ''),
          sku: String(form.get('sku') ?? ''),
          brand: String(form.get('brand') ?? ''),
          description: String(form.get('description') ?? ''),
        }),
      }, token);
      setProducts((items) => [...items, created].sort((a, b) => a.name.localeCompare(b.name)));
      setSelected(created.id);
      setShowProductForm(false);
      formElement.reset();
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Не удалось создать товар');
    } finally {
      setSaving(false);
    }
  }

  async function submitProductUpdate(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedProduct) return;
    const formElement = event.currentTarget;
    const form = new FormData(formElement);
    setSaving(true);
    setError('');
    try {
      const updated = await api<Product>('/api/v1/products/' + selectedProduct.id, {
        method: 'PATCH',
        body: JSON.stringify({
          expected_version: selectedProduct.version,
          name: String(form.get('name') ?? ''),
          sku: String(form.get('sku') ?? ''),
          brand: String(form.get('brand') ?? ''),
          description: String(form.get('description') ?? ''),
        }),
      }, token);
      setProducts((items) => items.map((item) => item.id === updated.id ? updated : item).sort((a, b) => a.name.localeCompare(b.name)));
      setShowProductEdit(false);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Не удалось обновить товар');
      if (e instanceof Error && e.message.includes('409')) await loadProducts();
    } finally {
      setSaving(false);
    }
  }

  async function archiveProduct() {
    if (!selectedProduct || !window.confirm('Архивировать товар и все его активные варианты? Исторические ссылки сохранятся.')) return;
    setSaving(true);
    setError('');
    try {
      await api<void>('/api/v1/products/' + selectedProduct.id + '/archive', {
        method: 'POST',
        body: JSON.stringify({ expected_version: selectedProduct.version }),
      }, token);
      setShowProductEdit(false);
      setEditingVariantId(null);
      await loadProducts();
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Не удалось архивировать товар');
    } finally {
      setSaving(false);
    }
  }

  async function submitVariantUpdate(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedProduct || !editingVariantId) return;
    const current = variants.find((item) => item.id === editingVariantId);
    if (!current) return;
    const formElement = event.currentTarget;
    const form = new FormData(formElement);
    const decimal = (key: string) => {
      const value = String(form.get(key) ?? '').trim().replace(',', '.');
      return value === '' ? null : value;
    };
    const foam = String(form.get('foam_present') ?? '');
    setSaving(true);
    setError('');
    try {
      const updated = await api<Variant>('/api/v1/products/' + selectedProduct.id + '/variants/' + current.id, {
        method: 'PATCH',
        body: JSON.stringify({
          expected_version: current.version,
          variant_code: String(form.get('variant_code') ?? ''),
          name: String(form.get('name') ?? ''),
          diameter_mm: decimal('diameter_mm'),
          thickness_mm: decimal('thickness_mm'),
          shape: String(form.get('shape') ?? ''),
          material: String(form.get('material') ?? ''),
          foam_present: foam === '' ? null : foam === 'true',
          pieces_per_pack: decimal('pieces_per_pack'),
        }),
      }, token);
      setVariants((items) => items.map((item) => item.id === updated.id ? updated : item).sort((a, b) => a.name.localeCompare(b.name)));
      setEditingVariantId(null);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Не удалось обновить вариант');
      if (e instanceof Error && e.message.includes('409')) await loadVariants(selectedProduct.id);
    } finally {
      setSaving(false);
    }
  }

  async function archiveVariant(variant: Variant) {
    if (!selectedProduct || !window.confirm('Архивировать вариант? Исторические ссылки сохранятся.')) return;
    setSaving(true);
    setError('');
    try {
      await api<void>('/api/v1/products/' + selectedProduct.id + '/variants/' + variant.id + '/archive', {
        method: 'POST',
        body: JSON.stringify({ expected_version: variant.version }),
      }, token);
      setVariants((items) => items.filter((item) => item.id !== variant.id));
      setEditingVariantId(null);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Не удалось архивировать вариант');
      if (e instanceof Error && e.message.includes('409')) await loadVariants(selectedProduct.id);
    } finally {
      setSaving(false);
    }
  }

  async function submitVariant(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selected) return;
    const formElement = event.currentTarget;
    const form = new FormData(formElement);
    const decimal = (key: string) => {
      const value = String(form.get(key) ?? '').trim().replace(',', '.');
      return value === '' ? null : value;
    };
    const foam = String(form.get('foam_present') ?? '');
    setSaving(true);
    setError('');
    try {
      const created = await api<Variant>('/api/v1/products/' + selected + '/variants', {
        method: 'POST',
        body: JSON.stringify({
          variant_code: String(form.get('variant_code') ?? ''),
          name: String(form.get('name') ?? ''),
          diameter_mm: decimal('diameter_mm'),
          thickness_mm: decimal('thickness_mm'),
          shape: String(form.get('shape') ?? ''),
          material: String(form.get('material') ?? ''),
          foam_present: foam === '' ? null : foam === 'true',
          pieces_per_pack: decimal('pieces_per_pack'),
        }),
      }, token);
      setVariants((items) => [...items, created].sort((a, b) => a.name.localeCompare(b.name)));
      setShowVariantForm(false);
      formElement.reset();
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Не удалось создать вариант');
    } finally {
      setSaving(false);
    }
  }

  const selectedProduct = products.find((p) => p.id === selected) ?? null;

  return (
    <main className="app-shell">
      <header className="topbar">
        <a className="brand" href="#"><span className="brand-mark">IR</span><span><b>Inventory RS</b><small>Склад и финансы</small></span></a>
        <div className="topbar-actions">{token && user ? <><span className="user-label">{user.display_name}</span><button className="secondary logout-button" onClick={() => void logout()}>Выйти</button></> : <span className="environment"><i /> FOUNDATION</span>}</div>
      </header>

      {error && <div className="alert" role="alert">{error}<button onClick={() => setError('')}>×</button></div>}
      {!token ? <section className="login-panel">
        <div className="login-card">
          <p className="eyebrow">ЗАЩИЩЁННЫЙ ДОСТУП</p>
          <h1>Вход в Inventory RS</h1>
          <p className="subheading">Используй учётную запись владельца, созданную при первом запуске.</p>
          <form onSubmit={submitLogin} className="login-form">
            <label>Email<input name="email" type="email" autoComplete="username" required /></label>
            <label>Пароль<input name="password" type="password" autoComplete="current-password" required /></label>
            <button className="primary" disabled={saving}>{saving ? 'Входим…' : 'Войти'}</button>
          </form>
        </div>
      </section> : <>
      <section className="page-heading">
        <div><p className="eyebrow">УПРАВЛЕНИЕ ДАННЫМИ</p><h1>Каталог товаров</h1><p className="subheading">Товары и отдельно учитываемые варианты. Данные хранятся в PostgreSQL.</p></div>
        <button className="primary" onClick={() => setShowProductForm((v) => !v)}>＋ Новый товар</button>
      </section>

      <section className="form-panel supplier-panel">
        <div className="panel-heading">
          <div><p className="eyebrow">ЗАКУПКИ</p><h2>Поставщики <span className="count">{suppliers.length}</span></h2></div>
          <button className="secondary" onClick={() => { setEditingSupplierId(null); setShowSupplierForm((value) => !value); }}>＋ Добавить</button>
        </div>
        {showSupplierForm && <form key={editingSupplierId ?? "new"} onSubmit={submitSupplier} className="form-grid">
          <label>Название *<input name="name" required maxLength={180} defaultValue={suppliers.find((item) => item.id === editingSupplierId)?.name ?? ''} /></label>
          <label>Внешний номер / код<input name="external_reference" maxLength={120} defaultValue={suppliers.find((item) => item.id === editingSupplierId)?.external_reference ?? ''} /></label>
          <label className="wide">Заметки<textarea name="notes" rows={2} defaultValue={suppliers.find((item) => item.id === editingSupplierId)?.notes ?? ''} /></label>
          <div className="form-actions"><button type="button" className="secondary" onClick={() => { setShowSupplierForm(false); setEditingSupplierId(null); }}>Отмена</button><button className="primary" disabled={saving}>{saving ? 'Сохранение…' : editingSupplierId ? 'Сохранить' : 'Создать поставщика'}</button></div>
        </form>}
        {suppliers.length === 0 ? <p className="muted">Поставщиков пока нет.</p> : <div className="supplier-list">{suppliers.map((supplier) => <div className="supplier-row" key={supplier.id}>
          <div><b>{supplier.name}</b><small>{supplier.external_reference || supplier.notes || 'Без дополнительных данных'}</small></div>
          <div className="supplier-actions"><button className="text-button" onClick={() => { setEditingSupplierId(supplier.id); setShowSupplierForm(true); }}>Изменить</button><button className="text-button danger" disabled={saving} onClick={() => void archiveSupplier(supplier)}>В архив</button></div>
        </div>)}</div>}
      </section>

      {showProductForm && <section className="form-panel">
        <div className="panel-heading"><div><p className="eyebrow">КАТАЛОГ</p><h2>Новый товар</h2></div><button className="icon-button" onClick={() => setShowProductForm(false)}>×</button></div>
        <form onSubmit={submitProduct} className="form-grid">
          <label>Название *<input name="name" required maxLength={180} placeholder="Например, X-Raypad Jade Air" /></label>
          <label>Артикул / SKU<input name="sku" maxLength={80} placeholder="Необязательно" /></label>
          <label>Бренд<input name="brand" maxLength={120} /></label>
          <label className="wide">Описание<textarea name="description" rows={2} /></label>
          <div className="form-actions"><button type="button" className="secondary" onClick={() => setShowProductForm(false)}>Отмена</button><button className="primary" disabled={saving}>{saving ? 'Сохранение…' : 'Создать товар'}</button></div>
        </form>
      </section>}

      {showProductEdit && selectedProduct && <section className="form-panel">
        <div className="panel-heading"><div><p className="eyebrow">КАТАЛОГ</p><h2>Редактирование товара</h2></div><button className="icon-button" onClick={() => setShowProductEdit(false)}>×</button></div>
        <form onSubmit={submitProductUpdate} className="form-grid">
          <label>Название *<input name="name" required maxLength={180} defaultValue={selectedProduct.name} /></label>
          <label>Артикул / SKU<input name="sku" maxLength={80} defaultValue={selectedProduct.sku ?? ''} /></label>
          <label>Бренд<input name="brand" maxLength={120} defaultValue={selectedProduct.brand ?? ''} /></label>
          <label className="wide">Описание<textarea name="description" rows={2} defaultValue={selectedProduct.description ?? ''} /></label>
          <div className="form-actions"><button type="button" className="secondary" onClick={() => setShowProductEdit(false)}>Отмена</button><button className="primary" disabled={saving}>{saving ? 'Сохранение…' : 'Сохранить изменения'}</button></div>
        </form>
      </section>}

      <section className="catalog-layout">
        <aside className="product-list">
          <div className="list-heading"><span>ТОВАРЫ</span><b>{products.length}</b></div>
          {loading ? <p className="muted empty">Загрузка каталога…</p> : products.length === 0 ? <div className="empty"><span className="empty-icon">□</span><b>Каталог пока пуст</b><p>Создай первый товар — варианты добавляются отдельно.</p></div> : products.map((product) => (
            <button key={product.id} className={'product-item ' + (selected === product.id ? 'active' : '')} onClick={() => setSelected(product.id)}>
              <span className="product-avatar">{product.name.slice(0, 1).toUpperCase()}</span>
              <span className="product-copy"><b>{product.name}</b><small>{product.brand || product.sku || 'Без бренда'}</small></span>
              <span className="chevron">›</span>
            </button>
          ))}
        </aside>

        <section className="detail-panel">
          {!selectedProduct ? <div className="empty detail-empty"><span className="empty-icon">▤</span><b>Выбери товар</b><p>Здесь появятся его варианты и параметры.</p></div> : <>
            <div className="detail-heading">
              <div><p className="eyebrow">КАРТОЧКА ТОВАРА</p><h2>{selectedProduct.name}</h2><p className="muted">{selectedProduct.brand || 'Бренд не указан'}{selectedProduct.sku ? ' · ' + selectedProduct.sku : ''}</p></div>
              <div className="detail-actions">
                <button className="secondary" onClick={() => { setShowProductEdit((v) => !v); setShowVariantForm(false); }}>Редактировать</button>
                <button className="secondary" onClick={() => void archiveProduct()} disabled={saving}>Архивировать</button>
                <button className="secondary" onClick={() => setShowVariantForm((v) => !v)}>＋ Добавить вариант</button>
              </div>
            </div>
            {selectedProduct.description && <p className="description">{selectedProduct.description}</p>}

            {showVariantForm && <form onSubmit={submitVariant} className="variant-form">
              <div className="form-title">Новый вариант товара</div>
              <div className="form-grid">
                <label>Код варианта *<input name="variant_code" required placeholder="Например, 6.5-MM" /></label>
                <label>Название варианта *<input name="name" required placeholder="6,5 мм" /></label>
                <label>Диаметр, мм<input name="diameter_mm" inputMode="decimal" placeholder="6,5" /></label>
                <label>Толщина, мм<input name="thickness_mm" inputMode="decimal" placeholder="0,85" /></label>
                <label>Форма<input name="shape" placeholder="Balanced Flat" /></label>
                <label>Материал<input name="material" placeholder="PTFE" /></label>
                <label>Наличие пены<select name="foam_present" defaultValue=""><option value="">Не указано</option><option value="true">Есть</option><option value="false">Нет</option></select></label>
                <label>Точек в упаковке<input name="pieces_per_pack" inputMode="numeric" placeholder="40" /></label>
                <div className="form-actions"><button type="button" className="secondary" onClick={() => setShowVariantForm(false)}>Отмена</button><button className="primary" disabled={saving}>{saving ? 'Сохранение…' : 'Добавить вариант'}</button></div>
              </div>
            </form>}

            <div className="variant-heading"><div><h3>Варианты</h3><p className="muted">Конфигурации, которые можно учитывать на складе отдельно</p></div><span className="count">{variants.length}</span></div>
            {variants.length === 0 ? <div className="empty variants-empty"><b>Вариантов пока нет</b><p>Добавь первый вариант с нужными характеристиками.</p></div> : <div className="table-wrap"><table><thead><tr><th>Вариант</th><th>Диаметр</th><th>Толщина</th><th>Форма</th><th>Материал</th><th>Пена</th><th>Точек / уп.</th><th>Действия</th></tr></thead><tbody>{variants.map((variant) => <tr key={variant.id}><td><b>{variant.name}</b><small>{variant.variant_code}</small></td><td>{variant.diameter_mm ? formatDecimal(variant.diameter_mm) + ' мм' : '—'}</td><td>{variant.thickness_mm ? formatDecimal(variant.thickness_mm) + ' мм' : '—'}</td><td>{variant.shape || '—'}</td><td>{variant.material || '—'}</td><td>{variant.foam_present === null ? '—' : variant.foam_present ? 'Есть' : 'Нет'}</td><td>{formatDecimal(variant.pieces_per_pack)}</td><td><button className="text-button" onClick={() => setEditingVariantId(variant.id)}>Изменить</button><button className="text-button danger" onClick={() => void archiveVariant(variant)} disabled={saving}>В архив</button></td></tr>)}</tbody></table></div>}
            {editingVariantId && variants.find((item) => item.id === editingVariantId) && (() => {
              const item = variants.find((variant) => variant.id === editingVariantId)!;
              return <form onSubmit={submitVariantUpdate} className="variant-form">
                <div className="form-title">Редактирование варианта: {item.name}</div>
                <div className="form-grid">
                  <label>Код варианта *<input name="variant_code" required defaultValue={item.variant_code} /></label>
                  <label>Название варианта *<input name="name" required defaultValue={item.name} /></label>
                  <label>Диаметр, мм<input name="diameter_mm" inputMode="decimal" defaultValue={item.diameter_mm ?? ''} /></label>
                  <label>Толщина, мм<input name="thickness_mm" inputMode="decimal" defaultValue={item.thickness_mm ?? ''} /></label>
                  <label>Форма<input name="shape" defaultValue={item.shape ?? ''} /></label>
                  <label>Материал<input name="material" defaultValue={item.material ?? ''} /></label>
                  <label>Наличие пены<select name="foam_present" defaultValue={item.foam_present === null ? '' : String(item.foam_present)}><option value="">Не указано</option><option value="true">Есть</option><option value="false">Нет</option></select></label>
                  <label>Точек в упаковке<input name="pieces_per_pack" inputMode="numeric" defaultValue={item.pieces_per_pack ?? ''} /></label>
                  <div className="form-actions"><button type="button" className="secondary" onClick={() => setEditingVariantId(null)}>Отмена</button><button className="primary" disabled={saving}>{saving ? 'Сохранение…' : 'Сохранить вариант'}</button></div>
                </div>
              </form>;
            })()}
          </>}
        </section>
      </section>
      <footer className="footer"><span>Inventory RS · Foundation 0.1</span><span>PostgreSQL · Rust · React</span></footer>
      </>}
    </main>
  );
}

ReactDOM.createRoot(document.getElementById('root')!).render(<App />);

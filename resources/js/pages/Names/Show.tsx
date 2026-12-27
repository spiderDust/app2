import { Head, Link } from '@inertiajs/react';
import SiteHeader from '../../components/SiteHeader';
import type { Credit, Name } from '../../types';

interface Props {
    name: Name;
    credits: Credit[];
}

export default function ShowName({ name, credits }: Props) {
    return (
        <>
            <Head title={`${name.primary_name} — OpenIMDb`} />
            <SiteHeader />
            <main className="page-layout">
                <h1 className="page-layout__title">{name.primary_name}</h1>
                <p className="title-card__meta">
                    {name.birth_year ?? '—'}
                    {name.death_year ? ` – ${name.death_year}` : ''} · {name.imdb_id}
                </p>
                {name.biography && <p style={{ marginBlockStart: '1rem' }}>{name.biography}</p>}
                <section className="page-layout__section" style={{ marginBlockStart: '2rem' }}>
                    <h2 className="page-layout__title">Credits</h2>
                    <div className="card-grid">
                        {credits.map((credit) => (
                            <div className="person-card" key={credit.id}>
                                {credit.title && (
                                    <Link className="person-card__name" href={`/titles/${credit.title.imdb_id}`}>
                                        {credit.title.primary_title}
                                    </Link>
                                )}
                                <span className="person-card__role">
                                    {credit.category}
                                    {credit.characters ? ` · ${credit.characters}` : ''}
                                </span>
                            </div>
                        ))}
                    </div>
                </section>
            </main>
        </>
    );
}

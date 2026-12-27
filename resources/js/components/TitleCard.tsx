import { Link } from '@inertiajs/react';
import type { Title } from '../types';
import RatingStars from './RatingStars';

interface Props {
    title: Title;
}

export default function TitleCard({ title }: Props) {
    return (
        <Link className="title-card" href={`/titles/${title.imdb_id}`}>
            {title.primary_image_url ? (
                <img
                    className="title-card__poster"
                    src={title.primary_image_url}
                    alt={title.primary_title}
                    loading="lazy"
                />
            ) : (
                <div className="title-card__poster title-card__poster--placeholder" aria-hidden="true">
                    ★
                </div>
            )}
            <span className="title-card__name">{title.primary_title}</span>
            <span className="title-card__meta">
                {title.start_year ?? '—'} · {title.title_type}
            </span>
            <RatingStars rating={title.average_rating} votes={title.num_votes} />
        </Link>
    );
}

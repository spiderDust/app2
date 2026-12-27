interface Props {
    rating: number | null;
    votes?: number;
}

export default function RatingStars({ rating, votes }: Props) {
    return (
        <span className="rating-stars">
            <span>{rating === null ? '—' : rating.toFixed(1)}</span>
            {votes !== undefined && <span className="rating-stars__count">({votes.toLocaleString()})</span>}
        </span>
    );
}

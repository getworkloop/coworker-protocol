"""Compare two selected clauses from saved writing reviews."""
import argparse

import review


def compare(before, after):
    for key, name in [('grade', 'Voice'), ('clarity', 'Actor clarity')]:
        old, new = before.get(key), after.get(key)
        if not old or not new:
            yield name, 'missing assessment'
        elif (old['dimension'], old['rubric']) != (new['dimension'], new['rubric']):
            yield name, 'different criteria'
        elif old['result'] is None or new['result'] is None:
            yield name, 'abstention'
        else:
            a, b = old['result'], new['result']
            change = 'improved' if b > a else 'declined' if b < a else 'unchanged'
            yield name, f'{a:+d} → {b:+d} ({change})'


def select(value):
    try:
        identifier, number = value.split(':')
        clauses = review.load(identifier)['clauses']
        if 1 <= int(number) <= len(clauses):
            return clauses[int(number) - 1]
    except (ValueError, OSError):
        pass
    raise argparse.ArgumentTypeError('Choose a saved review ID and clause number, starting at 1.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('before', type=select)
    parser.add_argument('after', type=select)
    args = parser.parse_args()
    print('Before:', args.before['text'])
    print('After:', args.after['text'])
    for name, change in compare(args.before, args.after):
        print(name, change)

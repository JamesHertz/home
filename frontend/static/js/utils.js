const MONTHS = [
	'Jan',  'Feb', 'Mar', 'Apr',
	'May',  'Jun', 'Jul', 'Aug',
	'Sept', 'Oct', 'Nov', 'Dec',
];


// expects date to be in the form `year-month`

/**
  * @param {String} date
*/
function formatDate(date) {
	const parts = date.split('-');

	console.assert(parts.length == 2, `invalid date '${date}'`);

	const month = Number(parts[1]);

	console.assert(month <= 12 && month > 0, `invalid date '${date}'`);
	return `${MONTHS[month - 1]} ${parts[0]}`
}

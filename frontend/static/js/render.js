
/**
  *	@returns {HTMLHtmlElement}
*/
function elt(type, props = {}, ...children) {
	let dom = document.createElement(type);

	if(props) {
		if (typeof props === 'object') Object.assign(dom, props);
		else children = [props, ...children];
	}

	for (let child of children) {
		if (typeof child != "string") dom.appendChild(child);
		else dom.appendChild(document.createTextNode(child));
	}
	return dom;
}

const e_data = [
	{
		degree: 'Msc in Computer Science',
		duration: {
			start: '2023-09',
			end:   'now'
		},
		metadata: {
			'Specialization': 'Distributed and Parallel Systems',
		}
	},

	{
		degree: 'Bsc in Computer Science',
		duration: {
			start: '2020-09',
			end:   '2023-07',
		},
	}
];


function makeDate(date){
	if(date == 'now') 
		return elt('b', {}, 'now');

	// const {label, date} = date;
	return elt(
		'time', { datetime: date }, formatDate(date)
	);
}

function renderEducation() {
	const education = document.querySelector('section.education');
	for (const entry of e_data) {
		let {degree, duration, metadata} = entry;
		const course = elt(
			'article', 
			{ className: 'e-entry' },
			elt('h2', {}, degree),
			elt('div', {}, makeDate(duration.start), ' - ', makeDate(duration.end))
		);

		if(metadata) {
			course.appendChild(
				elt(
					'div', 
					{ className: 'specialization' }, 
					...Object.keys(metadata).map(
						key => elt('p', {}, elt('b', {}, key), ' ', metadata[key])
					)
				)
			)
		}
		education.appendChild(course);
	}
}

// renderEducation()
// {
// 	'position': 'Junior QA Engineer',
// 	'institution' : 'Nokia',
// 	'duration': '2026-11',
// 	'description': ''

/**
  * @param {{
  *		position: string, 
  * 	institution: string,
  * 	duration: (string | { start: string, end: string }),
  *		description: string,
  *		meta?: Object<string, string>		
  * }[]} timeline
*/	
function renderTimeline(timeline) {

// <div class='cp-name'> QA Engineer </div>
// <div class='cp-dashboard'>
// 	<div class='cp-meta'>
// 		<span> Nokia </span>
// 		<span> 
// 			<time datetime='2026-11'> Nov 2026</time> - <b>now</b>
// 		</span>
// 	</div>
// 	<div class='cp-description'>
// 		Delivered practical lectures to two classes of 30 students each in an introductory programming course, covering Java and Python.
// 	</div>
// </div>

	return elt(
		'div', { className: 'timeline' },
		elt('div', { className: 'timeline-bar' }),
		elt(
			'div', 
			{ className: 'timeline-positions'},
			...timeline.map(
				exp => elt(
					'div', { className: 'tp-position' },
					elt('div', { className: 'tp-name' }, exp.position),
					elt('div', { className: 'tp-dashboard' },
						elt('div', { className: 'tp-meta' },
							elt('span', exp.institution),
							elt('span', {},
								...(
									typeof exp.duration == 'string' ?
										[makeDate(exp.duration), ' - ', makeDate('now')] :
										[makeDate(exp.duration.start), ' - ', makeDate(exp.duration.end)]
								)
							)
						),
					elt('div', { className: 'tp-description' }, 
						elt('span', exp.description),
						...Object.entries(exp.meta || {}).flatMap(
							([key, value]) => [
								// elt('br'), elt('br'),
								elt('p', {}, elt('b', `${key}: `), value)
							]
						)
					)
				)
			)
		))
	);
}



const target = document.querySelector('.education-v2');
target.appendChild(
	renderTimeline(
		e_data.map(entry => ({
			position: entry.degree,
			duration: entry.duration,
			institution: 'NOVA FCT',
			description: entry.metadata ? 
				Object.entries(entry.metadata).map(([key, value]) => `${key}: ${value}`).join('. ') : '',
			meta: {'</>': 'Docker • Git', 'Languages': 'Rust'}
		}))
	)
)

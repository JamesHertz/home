const picker = document.getElementById('picker');

//const tags = [
//  ['java',   "data-tag='java'"],
// 	['python', "data-tag='python'"],
// 	['docker', "data-tag^='docker'"],
// 	['bash',   "data-tag='bash'"],
// 	['golang', "data-tag='golang'"],
// 	['aws',    "data-tag^='aws'"],
// ];
//
// const select = document.getElementById('tag-select');
// for (const [label, condition] of tags) {
// 	select.add(new Option(label, condition));
// }

function getElements() {
	return Array.from( 
		document.querySelectorAll(`.home-tags > span`) 
	)
}

function updateCond() {
	// cond = select.value;
	const state = getComputedStyle( getElements()[0] );
	picker.value = state.getPropertyValue('--color').trim()
}

// select.addEventListener('change', updateCond);
picker.addEventListener('input', () => {
	for(const t of getElements()) {
		t.style.setProperty('--color', picker.value);
	}
});

updateCond();

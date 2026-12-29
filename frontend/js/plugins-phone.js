/* Scriptora – pluginurile de pe paginile de telefon. PAGE este 'remote' sau 'follow'. */
(async()=>{for(const p of await plugList()){const js=p.manifest[PAGE],css=p.manifest[PAGE+'Css'];if(js||css)await plugStart(p,plugBase(p,()=>({})),js,css)}})();

package MiniclipAS3Intro_fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol77")]
   public dynamic class mcAnimation_5 extends MovieClip
   {
      
      public function mcAnimation_5()
      {
         super();
         addFrameScript(120,frame121);
      }
      
      internal function frame121() : *
      {
         stop();
         (parent as MiniclipIntro).mcBackground.play();
      }
   }
}


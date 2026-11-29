package MiniclipAS3Intro_fla
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol61")]
   public dynamic class mcBackground_3 extends MovieClip
   {
      
      public var miniclipLink:SimpleButton;
      
      public function mcBackground_3()
      {
         super();
         addFrameScript(0,frame1,11,frame12);
      }
      
      internal function frame12() : *
      {
         stop();
         (parent as MiniclipIntro).finished();
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}


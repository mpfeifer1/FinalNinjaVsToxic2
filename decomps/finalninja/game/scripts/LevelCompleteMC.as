package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol169")]
   public dynamic class LevelCompleteMC extends MovieClip
   {
      
      public function LevelCompleteMC()
      {
         super();
         addFrameScript(25,this.frame26);
      }
      
      internal function frame26() : *
      {
         stop();
      }
   }
}


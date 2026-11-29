package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1507")]
   public dynamic class SpawnMC1 extends MovieClip
   {
      
      public function SpawnMC1()
      {
         super();
         addFrameScript(0,this.frame1,19,this.frame20);
      }
      
      internal function frame20() : *
      {
         stop();
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

